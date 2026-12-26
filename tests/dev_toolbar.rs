use app::mail::{self, PREVIEWS};
use app::models::{Entity, EntityType, Item, ItemType, Locale, PropertyFilters, Setting, SortOrder, User, permissions};
use app::seeders::DEMO_EMAIL;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use spatie_permission::HasRoles;

const EMAIL: &str = "ada@example.com";

const CHOICE: &str = "dev_toolbar.choice";

/// The value the toolbar shows in its dialog after following the redirect.
fn revealed(response: &laravel::testing::TestResponse) -> String {
    response.assert_inertia().page().flash["devToolbar"]["value"]
        .as_str()
        .expect("a revealed value")
        .to_owned()
}

#[laravel::test]
async fn the_toolbar_does_not_exist_unless_enabled(app: Application) -> laravel::Result<()> {
    app.get("/setup")
        .await
        .assert_inertia()
        .equals("devToolbar", json!(null));

    app.post("/_dev/reset").await.assert_not_found();
    app.post("/_dev/demo-data").await.assert_not_found();
    app.post("/_dev/setup-token").await.assert_not_found();
    app.post("/_dev/login-code").await.assert_not_found();
    app.put("/_dev/google").await.assert_not_found();
    app.delete("/_dev/google").await.assert_not_found();
    app.put("/_dev/locale")
        .form([("locale", "fr")])
        .await
        .assert_not_found();
    app.get("/_dev/logs").await.assert_not_found();
    app.get("/_dev/mail").await.assert_not_found();
    app.get("/_dev/mail/login-code").await.assert_not_found();

    let user = User::factory().create().await?;
    app.post("/_dev/sessions")
        .form([("user", user.id.to_string())])
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn nothing_hides_or_shows_the_toolbar_unless_enabled(app: Application) -> laravel::Result<()> {
    for choice in ["hide", "show"] {
        app.get(format!("/setup?dev_toolbar={choice}"))
            .await
            .assert_ok()
            .assert_session_missing(CHOICE)
            .assert_inertia()
            .equals("devToolbar", json!(null));
    }

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn the_toolbar_lists_the_users_to_sign_in_as(app: Application) -> laravel::Result<()> {
    app.get("/setup")
        .await
        .assert_inertia()
        .equals("devToolbar.installed", false)
        .has_count("devToolbar.users", 0);

    let ada = create!(User::factory() { name: "Ada", email: EMAIL }).await?;
    create!(User::factory() { name: "Grace" }).await?;

    app.get("/login")
        .await
        .assert_inertia()
        .equals("devToolbar.installed", true)
        .equals("devToolbar.google", false)
        .equals("devToolbar.choice", json!(null))
        .has_count("devToolbar.users", 2)
        .equals("devToolbar.users.0.id", ada.id)
        .equals("devToolbar.users.0.email", EMAIL);

    app.get("/")
        .acting_as(&ada)
        .await
        .assert_inertia()
        .has_count("devToolbar.users", 0);

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn any_page_hides_or_shows_the_toolbar_for_the_session(app: Application) -> laravel::Result<()> {
    let hidden = app.get("/setup?dev_toolbar=hide").await;
    hidden.assert_redirect_to("/setup").assert_session_has(CHOICE, "hidden");
    app.get("/setup")
        .with_cookies_from(&hidden)
        .await
        .assert_inertia()
        .equals("devToolbar.choice", "hidden");

    let shown = app.get("/setup?dev_toolbar=show").with_cookies_from(&hidden).await;
    shown.assert_redirect_to("/setup").assert_session_has(CHOICE, "shown");
    app.get("/setup")
        .with_cookies_from(&shown)
        .await
        .assert_inertia()
        .equals("devToolbar.choice", "shown");

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn the_parameter_leaves_the_address_and_the_other_parameters_stay(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/activity-log?dev_toolbar=hide&log=security")
        .acting_as(&admin)
        .await
        .assert_status(302)
        .assert_redirect_to("/activity-log?log=security");
    app.get("/?dev_toolbar=show")
        .acting_as(&admin)
        .await
        .assert_status(302)
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn an_unknown_choice_changes_nothing(app: Application) -> laravel::Result<()> {
    app.get("/setup?dev_toolbar=maybe")
        .await
        .assert_ok()
        .assert_session_missing(CHOICE)
        .assert_inertia()
        .equals("devToolbar.choice", json!(null));

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn only_a_page_takes_the_choice(app: Application) -> laravel::Result<()> {
    app.put("/_dev/locale?dev_toolbar=hide")
        .from("/setup")
        .form([("locale", "fr")])
        .await
        .assert_redirect_to("/setup")
        .assert_session_missing(CHOICE);

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn the_choice_survives_signing_in_and_goes_with_signing_out(app: Application) -> laravel::Result<()> {
    let ada = User::factory().admin().create().await?;

    let hidden = app.get("/login?dev_toolbar=hide").await;
    let signed_in = app
        .post("/_dev/sessions")
        .with_cookies_from(&hidden)
        .form([("user", ada.id.to_string())])
        .await;
    signed_in.assert_authenticated_as(&ada);
    let collection = app.get("/").with_cookies_from(&signed_in).await;
    collection.assert_inertia().equals("devToolbar.choice", "hidden");
    app.get("/item-types")
        .with_cookies_from(&collection)
        .await
        .assert_inertia()
        .equals("devToolbar.choice", "hidden");

    let signed_out = app.post("/logout").with_cookies_from(&collection).await;
    signed_out.assert_guest();
    app.get("/login")
        .with_cookies_from(&signed_out)
        .await
        .assert_inertia()
        .equals("devToolbar.choice", json!(null));

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn the_shortcuts_work_while_the_toolbar_is_hidden(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    let grace = User::factory().create().await?;

    app.post("/_dev/sessions")
        .with_session(json!({ CHOICE: "hidden" }))
        .form([("user", grace.id.to_string())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&grace);
    app.get("/_dev/mail")
        .with_session(json!({ CHOICE: "hidden" }))
        .await
        .assert_inertia()
        .component("Dev/MailPreviews");

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn resetting_empties_the_application_and_shows_a_new_setup_token(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    storage::put("images/01ARZ3NDEKTSV4RRFFQ69G5FAV/128.webp", "an image").await?;
    let admin = User::factory().admin().create().await?;
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    let response = app.post("/_dev/reset").acting_as(&admin).follow_redirects().await;
    response
        .assert_inertia()
        .component("Setup/Create")
        .flash("devToolbar.title", "setup.token");
    response.assert_guest();

    assert!(!User::query().exists().await?);
    app.assert_database_empty("model_has_roles").await;
    disk.assert_missing("images/01ARZ3NDEKTSV4RRFFQ69G5FAV/128.webp").await;
    app.assert_database_count("role_has_permissions", 4).await;
    let settings = Setting::current().await?;
    assert_eq!(settings.locale, Locale::En);
    assert!(settings.accepts_setup_token(&revealed(&response)));

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn demo_data_replaces_the_application_and_signs_in_its_administrator(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    User::factory().admin().create().await?;
    User::factory().create().await?;
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    let response = app.post("/_dev/demo-data").follow_redirects().await;
    response.assert_inertia().component("Collection");

    let users = User::by_name().await?;
    assert_eq!(users.len(), 1);
    let demo = &users[0];
    assert_eq!(demo.email, DEMO_EMAIL);
    assert!(demo.has_role(permissions::ADMIN).await?);
    response.assert_authenticated_as(demo);
    assert_eq!(Setting::current().await?.locale, Locale::Fr);
    let item_types = ItemType::ordered().await?;
    assert_eq!(item_types.len(), 3);
    assert!(
        item_types.iter().all(|item_type| item_type.layout.is_some()),
        "every demo type has a card layout"
    );
    assert_eq!(
        Item::of(demo, None, None, &PropertyFilters::default(), &SortOrder::newest())
            .await?
            .total(),
        11
    );
    let images = Item::query()
        .filter(Item::image.is_not_null())
        .pluck(Item::image)
        .await?;
    assert_eq!(
        images.len(),
        3,
        "the demo data has items with an image and items without one"
    );
    for image in images.into_iter().flatten() {
        assert!(storage::exists(&format!("images/{}/384.webp", image.id)).await?);
    }
    let entity_types = EntityType::ordered().await?;
    let names: Vec<_> = entity_types
        .iter()
        .map(|entity_type| entity_type.plural.as_str())
        .collect();
    assert_eq!(names, ["Authors", "Countries", "Publishers", "Actors"]);
    assert!(
        entity_types.iter().all(|entity_type| entity_type.layout.is_some()),
        "every demo entity type has a card layout"
    );
    let entities = Entity::query().order_by(Entity::title).get().await?;
    let titles: Vec<_> = entities.iter().filter_map(|entity| entity.title.as_deref()).collect();
    assert_eq!(
        titles,
        [
            "C&F éditions",
            "Canada",
            "Carrie-Anne Moss",
            "Chilton Books",
            "David Revoy",
            "Élisabeth Vonarburg",
            "France",
            "Frank Herbert",
            "Gnome Press",
            "Gollancz",
            "Isaac Asimov",
            "Keanu Reeves",
            "Laurence Fishburne",
            "Matthias Kirschner",
            "Neil Gaiman",
            "Rebecca Ferguson",
            "Sandra Brandstätter",
            "Terry Pratchett",
            "Timothée Chalamet",
            "United Kingdom",
            "United States",
            "Ursula K. Le Guin",
            "Zendaya",
        ]
    );
    let allowing: Vec<_> = entity_types
        .iter()
        .map(|entity_type| entity_type.allows_image)
        .collect();
    assert_eq!(allowing, [true, false, false, false], "only authors can have an image");
    let with_page: Vec<_> = entity_types.iter().map(|entity_type| entity_type.has_page).collect();
    assert_eq!(with_page, [true, true, true, false], "all but the actors have a page");
    let portraits: Vec<_> = entities
        .iter()
        .filter(|entity| entity.image.is_some())
        .filter_map(|entity| entity.title.as_deref())
        .collect();
    assert_eq!(portraits, ["David Revoy"]);

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn a_new_setup_token_replaces_the_old_one(app: Application) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings {
        setup_token: "4Q7PK2ZD9XWM"
    })
    .await?;

    let response = app.post("/_dev/setup-token").follow_redirects().await;
    response.assert_inertia().component("Setup/Create");

    let settings = Setting::current().await?;
    assert!(!settings.accepts_setup_token("4Q7PK2ZD9XWM"));
    assert!(settings.accepts_setup_token(&revealed(&response)));

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn no_setup_token_once_installed(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.post("/_dev/setup-token").await.assert_redirect_to("/login");

    assert!(Setting::current().await?.setup_token.is_none());

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn the_shown_login_code_signs_the_user_in(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory() { email: EMAIL }).await?;

    let response = app
        .post("/_dev/login-code")
        .with_session(json!({ "login.email": EMAIL }))
        .follow_redirects()
        .await;
    response
        .assert_inertia()
        .component("Auth/VerifyCode")
        .flash("devToolbar.title", "code.label");

    app.post("/login")
        .with_cookies_from(&response)
        .form([("code", revealed(&response))])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&ada);

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn no_login_code_for_an_unknown_address(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.post("/_dev/login-code")
        .with_session(json!({ "login.email": "nobody@example.com" }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("devToolbar.message", "dev_toolbar.unknown_email")
        .missing_flash("devToolbar.value");

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn fake_google_settings_skip_the_check(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.put("/_dev/google")
        .from("/login")
        .await
        .assert_redirect_to("/login");
    assert!(Setting::current().await?.has_google());

    app.get("/login").await.assert_inertia().equals("googleEnabled", true);

    app.delete("/_dev/google")
        .from("/login")
        .await
        .assert_redirect_to("/login");
    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn anyone_switches_the_language(app: Application) -> laravel::Result<()> {
    app.put("/_dev/locale")
        .from("/setup")
        .form([("locale", "fr")])
        .await
        .assert_redirect_to("/setup");

    assert_eq!(Setting::current().await?.locale, Locale::Fr);

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn guests_sign_in_as_any_user(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    let grace = User::factory().create().await?;

    app.post("/_dev/sessions")
        .form([("user", grace.id.to_string())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&grace);

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn the_previews_list_every_email_in_the_application_language(app: Application) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    app.get("/_dev/mail")
        .await
        .assert_inertia()
        .component("Dev/MailPreviews")
        .has_count("emails", PREVIEWS.len())
        .equals("emails.0.id", "login-code")
        .equals("emails.0.subject", "Votre code de connexion à Omnia")
        .equals("locale", "fr")
        .equals("format", "html");

    app.get("/_dev/mail?locale=en&format=text")
        .await
        .assert_inertia()
        .equals("locale", "en")
        .equals("format", "text");

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn every_email_shows_in_each_language_and_format(app: Application) -> laravel::Result<()> {
    for preview in PREVIEWS {
        for locale in ["en", "fr"] {
            let url = format!("/_dev/mail/{}?locale={locale}", preview.id);

            app.get(&url)
                .await
                .assert_successful()
                .assert_header_contains("content-type", "text/html");
            app.get(format!("{url}&format=text"))
                .await
                .assert_successful()
                .assert_header_contains("content-type", "text/plain");
        }
    }

    app.get("/_dev/mail/unknown").await.assert_not_found();

    Ok(())
}

#[test]
fn every_email_view_has_a_preview() {
    for entry in std::fs::read_dir("resources/views/mail").expect("the mail views") {
        let path = entry.expect("a mail view").path();
        let view = path.file_stem().and_then(|stem| stem.to_str()).expect("a view name");

        assert!(
            mail::preview(view).is_some(),
            "{view} has no preview: add it to PREVIEWS in src/mail.rs"
        );
    }
}
