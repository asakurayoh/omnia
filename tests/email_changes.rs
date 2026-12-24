use app::actions::email_changes::{self, Rejected};
use app::mail::{ConfirmEmailChange, EmailChangeRequested};
use app::models::User;
use app::testing::{activities, copy_sessions, request_change, restore_sessions, revert_link, sign_in};
use laravel::auth::RememberToken;
use laravel::auth::social::Provider;
use laravel::cache;
use laravel::db::{self, values};
use laravel::mail;
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::testing::prelude::*;
use serde_json::json;

const OLD: &str = "ada@example.com";
const NEW: &str = "lovelace@example.com";

fn cookie_sessions() -> Application {
    app::testing::with_sessions_in("cookie")
}

async fn ada() -> laravel::Result<User> {
    create!(User::factory() {
        email: OLD,
        provider: Provider::GOOGLE,
        provider_id: "google-ada",
        remember_token: RememberToken::from("ada-remember-token"),
    })
    .await
}

/// The change and the token in the path of a link.
fn link_parts(path: &str) -> (Ulid, String) {
    let segments: Vec<&str> = path.split('?').next().expect("a path").split('/').collect();

    (segments[2].parse().expect("a change ID"), segments[3].to_owned())
}

#[laravel::test]
async fn the_link_asks_before_changing_anything(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;

    app.get(&link)
        .await
        .assert_inertia()
        .component("Auth/EmailLink")
        .equals("purpose", "confirm")
        .equals("account", user.name.as_str())
        .equals("email", NEW)
        .equals("problem", json!(null));

    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;

    Ok(())
}

#[laravel::test]
async fn confirming_changes_the_email_and_offers_to_sign_in_with_it(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let signed_in = sign_in(&app, &mail, OLD).await;
    signed_in.assert_authenticated_as(&user);

    app.post(&link)
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login?email=lovelace%40example.com")
        .assert_session_has("status", "profile.email_changed")
        .assert_guest();

    // Verified by the link, and no longer linked to the Google account of the old address...
    app.assert_database_has(
        "users",
        json!({ "id": user.id, "email": NEW, "provider": null, "provider_id": null, "remember_token": null }),
    )
    .await;
    app.assert_database_missing("users", json!({ "id": user.id, "email_verified_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_link_works_signed_out(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;

    app.post(&link)
        .await
        .assert_redirect_to("/login?email=lovelace%40example.com");

    app.assert_database_has("users", json!({ "id": user.id, "email": NEW }))
        .await;

    Ok(())
}

#[laravel::test]
async fn confirming_ends_every_session_of_the_user(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let other = create!(User::factory() { email: "grace@example.com" }).await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;

    for (id, owner) in [("ada-phone", &user.id), ("grace-laptop", &other.id)] {
        db::table("sessions")
            .insert(values! { id: id, user_id: owner, payload: "", last_activity: laravel::now() })
            .await?;
    }

    app.post(&link).await;

    app.assert_database_missing("sessions", json!({ "id": "ada-phone" }))
        .await;
    app.assert_database_has("sessions", json!({ "id": "grace-laptop" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_link_works_once(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;

    app.post(&link)
        .await
        .assert_redirect_to("/login?email=lovelace%40example.com");

    app.post(&link).await.assert_redirect_to(&link);
    app.get(&link).await.assert_inertia().equals("problem", "invalid");

    Ok(())
}

#[laravel::test]
async fn a_link_expires_after_an_hour(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;

    app.travel(61.minutes());

    app.get(&link).await.assert_inertia().equals("problem", "invalid");
    app.post(&link).await.assert_redirect_to(&link);
    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_tampered_link_changes_nothing(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let tampered = link.replacen("signature=", "signature=0", 1);

    app.get(&tampered).await.assert_inertia().equals("problem", "invalid");
    app.post(&tampered).await;

    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_newer_request_replaces_the_link(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let first = request_change(&app, &mail, &user, NEW).await;
    let second = request_change(&app, &mail, &user, "countess@example.com").await;

    app.get(&first).await.assert_inertia().equals("problem", "invalid");
    app.post(&second).await;

    app.assert_database_has("users", json!({ "id": user.id, "email": "countess@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_cancelled_change_has_no_working_link(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;

    app.delete("/profile/pending-email").acting_as(&user).await;

    app.get(&link).await.assert_inertia().equals("problem", "invalid");

    Ok(())
}

#[laravel::test]
async fn an_address_taken_in_the_meantime_is_refused(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    create!(User::factory() { email: NEW }).await?;

    app.get(&link).await.assert_inertia().equals("problem", "taken");
    app.post(&link).await.assert_redirect_to(&link);

    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;

    Ok(())
}

#[laravel::test]
async fn another_user_signed_in_on_the_browser_stays_signed_in(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let other = create!(User::factory() { email: "grace@example.com" }).await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let signed_in = sign_in(&app, &mail, "grace@example.com").await;

    app.post(&link)
        .with_cookies_from(&signed_in)
        .await
        .assert_authenticated_as(&other);

    app.assert_database_has("users", json!({ "id": user.id, "email": NEW }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_warning_link_asks_before_putting_back_the_old_address(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    request_change(&app, &mail, &user, NEW).await;

    mail.assert_queued_to::<EmailChangeRequested>(OLD);

    app.get(revert_link(&mail))
        .await
        .assert_inertia()
        .component("Auth/EmailLink")
        .equals("purpose", "revert")
        .equals("account", user.name.as_str())
        .equals("email", OLD)
        .equals("problem", json!(null));

    Ok(())
}

#[laravel::test]
async fn reverting_a_confirmed_change_puts_back_the_old_address(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);
    app.post(&link).await;

    // Whoever confirmed may have linked their own Google account since...
    let mut changed = User::find(user.id).await?.expect("the user");
    update!(changed {
        provider: Provider::GOOGLE,
        provider_id: "google-intruder"
    })
    .await?;
    db::table("sessions")
        .insert(values! { id: "intruder-laptop", user_id: user.id, payload: "", last_activity: laravel::now() })
        .await?;

    app.post(&revert)
        .await
        .assert_redirect_to("/login?email=ada%40example.com")
        .assert_session_has("status", "profile.email_reverted");

    app.assert_database_has(
        "users",
        json!({ "id": user.id, "email": OLD, "provider": null, "provider_id": null, "remember_token": null }),
    )
    .await;
    app.assert_database_missing("sessions", json!({ "id": "intruder-laptop" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn reverting_a_pending_change_cancels_it(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;

    app.post(revert_link(&mail))
        .await
        .assert_redirect_to("/login?email=ada%40example.com");

    app.get(&link).await.assert_inertia().equals("problem", "invalid");
    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_warning_link_works_once_and_for_three_days(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    request_change(&app, &mail, &user, NEW).await;
    let used = revert_link(&mail);
    app.post(&used).await;

    app.post(&used).await.assert_redirect_to(&used);
    app.get(&used).await.assert_inertia().equals("problem", "invalid");

    let user = User::find(user.id).await?.expect("the user");
    request_change(&app, &mail, &user, NEW).await;
    let expired = revert_link(&mail);

    app.travel(4.days());

    app.get(&expired).await.assert_inertia().equals("problem", "invalid");

    Ok(())
}

#[laravel::test]
async fn a_later_change_cannot_void_the_owners_warning_link(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();

    // With time standing still, both requests get the same creation time: their order must not depend on it.
    app.freeze_time();

    // Someone with the owner's session changes the email to their address, then again...
    let first = request_change(&app, &mail, &user, NEW).await;
    let owners_link = revert_link(&mail);
    app.post(&first).await;

    let user = User::find(user.id).await?.expect("the user");
    let second = request_change(&app, &mail, &user, "intruder@example.com").await;
    let intruders_link = revert_link(&mail);
    app.post(&second).await;

    // ...and uses the warning link that the second change sent to their own address.
    app.post(&intruders_link).await;
    app.assert_database_has("users", json!({ "id": user.id, "email": NEW }))
        .await;

    app.post(&owners_link)
        .await
        .assert_redirect_to("/login?email=ada%40example.com");

    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;
    app.get(&intruders_link)
        .await
        .assert_inertia()
        .equals("problem", "invalid");

    Ok(())
}

#[laravel::test]
async fn an_old_address_taken_since_is_not_put_back(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);
    app.post(&link).await;
    create!(User::factory() { email: OLD }).await?;

    app.get(&revert).await.assert_inertia().equals("problem", "taken");
    app.post(&revert).await.assert_redirect_to(&revert);

    app.assert_database_has("users", json!({ "id": user.id, "email": NEW }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_change_under_way_when_the_owner_reverts_sends_nothing(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);
    app.post(&link).await;

    // An intruder's request, signed in before the owner reverted, carries the user as it was then...
    let signed_in_before = User::find(user.id).await?.expect("the user");
    app.post(&revert).await;

    app.put("/profile")
        .acting_as(&signed_in_before)
        .form([("name", "Ada"), ("email", "intruder@example.com")])
        .await
        .assert_invalid_messages(&[("email", "errors.account_changed")]);

    assert!(
        !mail
            .queued::<ConfirmEmailChange>()
            .iter()
            .any(|queued| queued.to().iter().any(|to| to.to_string().contains("intruder")))
    );
    assert_eq!(email_changes::pending(&signed_in_before).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_tampered_warning_link_changes_nothing(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let tampered = revert_link(&mail).replacen("signature=", "signature=0", 1);
    app.post(&link).await;

    app.get(&tampered).await.assert_inertia().equals("problem", "invalid");
    app.post(&tampered).await;

    app.assert_database_has("users", json!({ "id": user.id, "email": NEW }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_warning_link_still_works_after_two_days(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);
    app.post(&link).await;

    app.travel(2.days());

    app.post(&revert)
        .await
        .assert_redirect_to("/login?email=ada%40example.com");
    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;

    Ok(())
}

#[laravel::test]
async fn reverting_signs_out_the_owners_browser(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);
    let signed_in = sign_in(&app, &mail, OLD).await;
    signed_in.assert_authenticated_as(&user);

    app.post(&revert).with_cookies_from(&signed_in).await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn clearing_the_cache_keeps_the_links_working(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);

    cache::flush().await?;
    app.post(&link)
        .await
        .assert_redirect_to("/login?email=lovelace%40example.com");

    cache::flush().await?;
    app.post(&revert)
        .await
        .assert_redirect_to("/login?email=ada%40example.com");

    Ok(())
}

#[laravel::test]
async fn links_stop_working_with_age_even_with_a_valid_signature(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let (change, confirm_token) = link_parts(&request_change(&app, &mail, &user, NEW).await);
    let (_, revert_token) = link_parts(&revert_link(&mail));

    app.travel(61.minutes());
    assert_eq!(
        email_changes::check(&change, &confirm_token).await?.unwrap_err(),
        Rejected::Invalid
    );
    assert!(email_changes::check_reversion(&change, &revert_token).await?.is_ok());

    app.travel(3.days());
    assert_eq!(
        email_changes::check_reversion(&change, &revert_token)
            .await?
            .unwrap_err(),
        Rejected::Invalid
    );

    Ok(())
}

#[laravel::test(app = app::testing::database_sessions)]
async fn a_session_saved_after_a_reversion_is_refused(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    request_change(&app, &mail, &user, NEW).await;
    let intruder = sign_in(&app, &mail, OLD).await;
    copy_sessions().await?;

    app.post(revert_link(&mail)).await;
    restore_sessions().await?;

    app.assert_database_has("sessions", json!({ "user_id": user.id })).await;
    app.get("/")
        .with_cookies_from(&intruder)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test(app = app::testing::database_sessions)]
async fn a_session_saved_after_a_confirmation_is_refused(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let signed_in = sign_in(&app, &mail, OLD).await;
    copy_sessions().await?;

    app.post(&link).await;
    restore_sessions().await?;

    app.assert_database_has("sessions", json!({ "user_id": user.id })).await;
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_remember_me_cookie_from_before_signs_nobody_in(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let confirm = request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);

    for (link, email) in [(&confirm, OLD), (&revert, NEW)] {
        let remembered = sign_in(&app, &mail, email)
            .await
            .cookie("remember_web")
            .expect("a \"remember me\" cookie");
        let mut user = User::find_or_fail(user.id).await?;
        let token = user.remember_token.clone();

        app.post(link).await;
        user.refresh().await?;
        update!(user { remember_token: token }).await?;

        app.get("/")
            .cookie("remember_web", &remembered)
            .await
            .assert_redirect_to("/login");
    }

    Ok(())
}

#[laravel::test(app = cookie_sessions)]
async fn sessions_kept_in_cookies_end_too(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    request_change(&app, &mail, &user, NEW).await;
    let signed_in = sign_in(&app, &mail, OLD).await;

    app.post(revert_link(&mail)).await;

    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test(app = app::testing::database_sessions)]
async fn the_user_signs_in_again_at_once_and_stays_signed_in(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    app.post(&link).await;

    let signed_in = sign_in(&app, &mail, NEW).await;

    app.get("/profile")
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_authenticated_as(&user);
    app.get("/profile")
        .cookie("remember_web", signed_in.cookie("remember_web").expect("a cookie"))
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn using_a_link_clears_the_history_of_the_users_browser_only(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    create!(User::factory() { email: "grace@example.com" }).await?;
    let mail = mail::fake();
    let confirm = request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);

    for (link, email, cleared) in [(&confirm, OLD, true), (&revert, "grace@example.com", false)] {
        let signed_in = sign_in(&app, &mail, email).await;
        let used = app.post(link).with_cookies_from(&signed_in).await;
        let next = app.get("/help").with_cookies_from(&used).await;

        assert_eq!(next.assert_inertia().page().clear_history, cleared, "{email}");
    }

    Ok(())
}

#[laravel::test]
async fn no_page_or_activity_shows_the_new_password_hash(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().admin() { email: OLD }).await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    app.post(&link).await;

    let user = User::find_or_fail(user.id).await?;
    // The start of every hash made here, without the slashes that JSON may escape...
    let hash = &user.password.as_ref().expect("a hash").as_str()[..7];

    for page in ["/", "/profile", "/activity-log"] {
        let shown = app.get(page).acting_as(&user).await;
        shown.assert_ok();
        assert!(!shown.text().contains(hash), "{page}");
    }
    for activity in activities().await? {
        assert!(!serde_json::to_string(&activity)?.contains(hash));
    }

    Ok(())
}
