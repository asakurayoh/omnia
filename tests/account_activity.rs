//! What the activity log records about accounts: users, email changes, setup, and who the console and the dev toolbar
//! act as.

use app::actions::activity_log;
use app::models::{Author, Locale, Setting, User};
use app::testing::{activities, google_accepts, last_activity, lose_app_key, request_change, revert_link, with_google};
use laravel::auth::social::{self, Provider};
use laravel::db::{self, col};
use laravel::mail;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

async fn events() -> laravel::Result<Vec<String>> {
    Ok(activities()
        .await?
        .into_iter()
        .map(|activity| {
            format!(
                "{}.{}",
                activity.log_name.unwrap_or_default(),
                activity.event.unwrap_or_default()
            )
        })
        .collect())
}

#[laravel::test]
async fn new_users_and_their_changes_are_logged_without_their_email(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() { name: "Ada", email: "ada@example.com" }).await?;

    app.put("/profile")
        .acting_as(&ada)
        .form([("name", "Ada Lovelace"), ("email", "ada@example.com")])
        .await
        .assert_redirect_to("/profile");

    let logged = activities().await?;
    assert_eq!(logged.len(), 2);
    assert_eq!(logged[0].log_name.as_deref(), Some("users"));
    assert_eq!(logged[0].event.as_deref(), Some("created"));
    assert_eq!(logged[0].subject_type.as_deref(), Some("user"));

    let renamed = &logged[1];
    assert_eq!(renamed.event.as_deref(), Some("updated"));
    assert_eq!(renamed.causer_id.as_deref(), Some(ada.id.to_string().as_str()));
    assert_eq!(
        renamed.attribute_changes,
        json!({ "old": { "name": "Ada" }, "attributes": { "name": "Ada Lovelace" } })
    );
    assert_eq!(renamed.properties["email"], json!("ada@example.com"));

    Ok(())
}

#[laravel::test]
async fn linking_a_google_account_is_logged_as_its_user(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() { email: "ada@example.com" }).await?;
    with_google(None).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("ada@example.com"),
    );

    app.get("/auth/google/callback").await.assert_authenticated_as(&ada);

    let linked = activities()
        .await?
        .into_iter()
        .find(|activity| activity.log_name.as_deref() == Some("users") && activity.event.as_deref() == Some("updated"))
        .expect("the link");
    assert_eq!(linked.causer_id.as_deref(), Some(ada.id.to_string().as_str()));
    assert_eq!(
        linked.attribute_changes["attributes"]["provider_id"],
        json!("google-123")
    );

    Ok(())
}

#[laravel::test]
async fn email_changes_are_logged_from_request_to_confirmation(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() {
        email: "ada@example.com",
        provider: Provider::GOOGLE,
        provider_id: "google-ada",
    })
    .await?;
    let mail = mail::fake();

    request_change(&app, &mail, &ada, "first@example.com").await;
    app.delete("/profile/pending-email")
        .acting_as(&ada)
        .await
        .assert_redirect_to("/profile");
    let ada = User::find_or_fail(ada.id).await?;
    let link = request_change(&app, &mail, &ada, "lovelace@example.com").await;
    app.post(&link).await.assert_redirect();

    assert_eq!(
        events().await?,
        [
            "users.created",
            "security.email_change_requested",
            "security.email_change_cancelled",
            "security.email_change_requested",
            "security.email_change_confirmed",
        ],
        "the confirmed address and the Google unlinking are not logged twice"
    );

    let logged = activities().await?;
    assert_eq!(logged[1].causer_id.as_deref(), Some(ada.id.to_string().as_str()));
    assert_eq!(logged[1].subject_id.as_deref(), Some(ada.id.to_string().as_str()));
    assert_eq!(logged[1].properties["new_email"], json!("first@example.com"));
    assert_eq!(logged[2].properties["new_email"], json!("first@example.com"));

    let confirmed = &logged[4];
    assert_eq!(
        confirmed.causer_id.as_deref(),
        Some(ada.id.to_string().as_str()),
        "the link proves the address"
    );
    assert_eq!(confirmed.subject_id.as_deref(), Some(ada.id.to_string().as_str()));
    assert_eq!(confirmed.properties["old_email"], json!("ada@example.com"));
    assert_eq!(confirmed.properties["new_email"], json!("lovelace@example.com"));
    assert_eq!(confirmed.properties["google_unlinked"], json!(true));

    Ok(())
}

#[laravel::test]
async fn reverting_an_email_change_is_logged(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() { email: "ada@example.com" }).await?;
    let mail = mail::fake();
    request_change(&app, &mail, &ada, "lovelace@example.com").await;
    let revert = revert_link(&mail);

    app.post(&revert).await.assert_redirect();

    let reverted = last_activity().await?;
    assert_eq!(reverted.event.as_deref(), Some("email_change_reverted"));
    assert_eq!(reverted.properties["new_email"], json!("ada@example.com"));
    assert_eq!(reverted.properties["google_unlinked"], json!(false));

    Ok(())
}

#[laravel::test]
async fn an_email_changed_by_the_console_is_logged_as_the_console(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() {
        name: "Ada Lovelace",
        email: "ada@example.com",
        provider: Provider::GOOGLE,
        provider_id: "google-ada",
    })
    .await?;

    app.command("user:email --force ada@example.com lovelace@example.com")
        .await
        .assert_successful();

    assert_eq!(
        events().await?,
        ["users.created", "security.email_replaced"],
        "the new address and the Google unlinking are not logged twice"
    );
    let replaced = last_activity().await?;
    assert_eq!(replaced.causer_type.as_deref(), Some("console"));
    assert_eq!(replaced.subject_type.as_deref(), Some("user"));
    assert_eq!(replaced.subject_id.as_deref(), Some(ada.id.to_string().as_str()));
    assert_eq!(
        replaced.properties,
        json!({
            "name": "Ada Lovelace",
            "old_email": "ada@example.com",
            "new_email": "lovelace@example.com",
            "google_unlinked": true,
        })
    );

    Ok(())
}

#[laravel::test]
async fn cancelling_without_a_pending_change_logs_nothing(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;

    app.delete("/profile/pending-email")
        .acting_as(&ada)
        .await
        .assert_redirect_to("/profile");

    assert_eq!(events().await?, ["users.created"]);

    Ok(())
}

#[laravel::test]
async fn setup_is_logged_as_the_first_administrator(app: Application) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings {
        setup_token: "4Q7PK2ZD9XWM"
    })
    .await?;

    app.post("/setup")
        .form([
            ("locale", "fr"),
            ("token", "4Q7PK2ZD9XWM"),
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
        ])
        .await
        .assert_redirect_to("/setup");

    let admin = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("the administrator");
    let completed = activities()
        .await?
        .into_iter()
        .find(|activity| activity.event.as_deref() == Some("setup_completed"))
        .expect("the setup");
    assert_eq!(completed.log_name.as_deref(), Some("security"));
    assert_eq!(completed.causer_id.as_deref(), Some(admin.id.to_string().as_str()));

    let logged = activities().await?;
    let created = logged
        .iter()
        .find(|activity| activity.log_name.as_deref() == Some("users"))
        .expect("the administrator's creation");
    assert_eq!(created.causer_type.as_deref(), Some("setup"));
    let language = logged
        .iter()
        .find(|activity| activity.log_name.as_deref() == Some("settings"))
        .expect("the language");
    assert_eq!(language.causer_id.as_deref(), Some(admin.id.to_string().as_str()));

    Ok(())
}

#[laravel::test]
async fn console_commands_are_logged_as_the_console(app: Application) -> laravel::Result<()> {
    app.command("setup:token").await.assert_successful();

    let generated = last_activity().await?;
    assert_eq!(generated.event.as_deref(), Some("setup_token_generated"));
    assert_eq!(generated.causer_type.as_deref(), Some("console"));
    assert_eq!(generated.properties, json!([]), "the token is never logged");

    with_google(None).await?;
    app.command("google:disable --force").await.assert_successful();

    let disabled = last_activity().await?;
    assert_eq!(disabled.log_name.as_deref(), Some("settings"));
    assert_eq!(disabled.causer_type.as_deref(), Some("console"));

    let _google = google_accepts();
    app.command("google:configure --client-id=123-abc.apps.googleusercontent.com --client-secret=secret --domain=")
        .await
        .assert_successful();

    let configured = last_activity().await?;
    assert_eq!(configured.properties["google_secret_changed"], json!(true));
    assert_eq!(configured.causer_type.as_deref(), Some("console"));

    Ok(())
}

/// Erase the Google client saved with `domain` twice: through the `Setting` model, then with `google:disable` once no
/// key decrypts its secret. The two entries are the same, and neither holds the secret.
async fn assert_erased_as_the_model_logs_it(app: &Application, domain: Option<&str>) -> laravel::Result<()> {
    with_google(domain).await?;
    let mut settings = Setting::current().await?;
    activity_log::as_author(Author::Console, async {
        update!(settings {
            google_client_id: None,
            google_client_secret: None,
            google_domain: None,
        })
        .await
    })
    .await?;
    let by_the_model = last_activity().await?;

    with_google(domain).await?;
    lose_app_key().await?;
    let ciphertext: String = db::table("settings")
        .filter(col("id").eq(Setting::ROW))
        .value("google_client_secret")
        .await?
        .expect("the lost secret");
    let before = activities().await?.len();

    app.command("google:disable --force").await.assert_successful();

    assert_eq!(activities().await?.len(), before + 1);
    let disabled = last_activity().await?;
    assert_eq!(disabled.log_name, by_the_model.log_name);
    assert_eq!(disabled.event, by_the_model.event);
    assert_eq!(disabled.description, by_the_model.description);
    assert_eq!(disabled.subject_type, by_the_model.subject_type);
    assert_eq!(disabled.subject_id, by_the_model.subject_id);
    assert_eq!(disabled.causer_type.as_deref(), Some("console"));
    assert_eq!(disabled.attribute_changes, by_the_model.attribute_changes);
    assert_eq!(disabled.properties, by_the_model.properties);
    let logged = serde_json::to_string(&disabled)?;
    assert!(!logged.contains(&ciphertext) && !logged.contains("\"secret\""));

    Ok(())
}

#[laravel::test]
async fn recovering_from_a_lost_app_key_is_logged_as_the_settings_model_logs_it(
    app: Application,
) -> laravel::Result<()> {
    assert_erased_as_the_model_logs_it(&app, None).await?;

    let mut settings = Setting::current().await?;
    update!(settings {
        setup_token: "4Q7PK2ZD9XWM"
    })
    .await?;
    assert_erased_as_the_model_logs_it(&app, Some("example.com")).await?;

    app.command("setup:token --regenerate").await.assert_successful();

    let generated = last_activity().await?;
    assert_eq!(generated.event.as_deref(), Some("setup_token_generated"));
    assert_eq!(generated.causer_type.as_deref(), Some("console"));
    assert_eq!(generated.properties, json!([]), "the token is never logged");

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn dev_toolbar_shortcuts_are_logged_as_the_dev_toolbar(app: Application) -> laravel::Result<()> {
    app.post("/_dev/setup-token").await.assert_redirect_to("/setup");

    let generated = last_activity().await?;
    assert_eq!(generated.event.as_deref(), Some("setup_token_generated"));
    assert_eq!(generated.causer_type.as_deref(), Some("dev_toolbar"));

    let ada = User::factory().create().await?;
    app.post("/_dev/sessions")
        .form([("user", ada.id.to_string())])
        .await
        .assert_authenticated_as(&ada);

    let signed_in = last_activity().await?;
    assert_eq!(signed_in.event.as_deref(), Some("signed_in"));
    assert_eq!(signed_in.properties["method"], json!("dev_toolbar"));
    assert_eq!(signed_in.causer_type.as_deref(), Some("user"));
    assert_eq!(signed_in.causer_id.as_deref(), Some(ada.id.to_string().as_str()));

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn demo_data_is_logged_as_the_dev_toolbar_whoever_is_signed_in(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    User::factory().create().await?;
    let grace = User::factory().create().await?;
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    app.post("/_dev/demo-data")
        .acting_as(&grace)
        .await
        .assert_redirect_to("/");

    // The demo item types, items, entity types and entities come between the administrator's creation and their sign-in.
    let events = events().await?;
    assert_eq!(events[..2], ["settings.updated", "users.created"]);
    assert_eq!(events.last().map(String::as_str), Some("security.signed_in"));
    assert!(events[2..events.len() - 1].iter().all(|event| {
        [
            "item_types.created",
            "items.created",
            "entity_types.created",
            "entities.created",
        ]
        .contains(&event.as_str())
    }));
    let logged = activities().await?;
    assert!(
        logged[1..logged.len() - 1]
            .iter()
            .all(|activity| activity.causer_type.as_deref() == Some("dev_toolbar"))
    );

    Ok(())
}

#[laravel::test]
async fn the_seeded_demo_administrator_is_logged_as_the_console(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    app.command("db:seed").await.assert_successful();

    let logged = activities().await?;
    assert_eq!(logged[0].log_name.as_deref(), Some("users"));
    assert!(
        logged
            .iter()
            .all(|activity| activity.causer_type.as_deref() == Some("console"))
    );

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn the_dev_toolbar_clears_the_log_but_for_one_entry(app: Application) -> laravel::Result<()> {
    User::factory().count(3).create().await?;

    app.delete("/_dev/activity-log")
        .header("Referer", "/login")
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Auth/Login")
        .flash("devToolbar.message", "dev_toolbar.activity_log_cleared");

    let logged = activities().await?;
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].event.as_deref(), Some("activity_log_cleared"));
    assert_eq!(logged[0].log_name.as_deref(), Some("security"));
    assert_eq!(logged[0].causer_type.as_deref(), Some("dev_toolbar"));

    Ok(())
}

#[laravel::test]
async fn only_the_dev_toolbar_clears_the_log(app: Application) {
    app.delete("/_dev/activity-log").await.assert_not_found();
}
