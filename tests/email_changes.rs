use app::actions::email_changes::{self, Rejected};
use app::mail::{ConfirmEmailChange, EmailChangeRequested, LoginCode};
use app::models::User;
use laravel::auth::social::Provider;
use laravel::cache;
use laravel::db::{self, values};
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const OLD: &str = "ada@example.com";
const NEW: &str = "lovelace@example.com";

async fn ada() -> laravel::Result<User> {
    create!(User::factory() {
        email: OLD,
        provider: Provider::GOOGLE,
        provider_id: "google-ada",
    })
    .await
}

/// Ask to change the email of `user` to `email`, and return the path of the link emailed to the new address.
async fn request_change(app: &Application, mail: &MailFake, user: &User, email: &str) -> String {
    app.put("/profile")
        .acting_as(user)
        .form([("name", user.name.as_str()), ("email", email)])
        .await
        .assert_redirect_to("/profile");

    let queued = mail.queued::<ConfirmEmailChange>();

    path_of(&queued.last().expect("a queued confirmation link").mailable().url)
}

/// The path of the "It wasn't me" link of the last warning sent to an old address.
fn revert_link(mail: &MailFake) -> String {
    let queued = mail.queued::<EmailChangeRequested>();

    path_of(&queued.last().expect("a queued warning").mailable().url)
}

/// The change and the token in the path of a link.
fn link_parts(path: &str) -> (Ulid, String) {
    let segments: Vec<&str> = path.split('?').next().expect("a path").split('/').collect();

    (segments[2].parse().expect("a change ID"), segments[3].to_owned())
}

fn path_of(url: &str) -> String {
    let origin = url.find("://").map_or(0, |scheme| scheme + 3);

    url[url[origin..].find('/').expect("a path") + origin..].to_owned()
}

/// Sign in as `email` with a one-time code, and return the response that carries the signed-in session.
async fn sign_in(app: &Application, mail: &MailFake, email: &str) -> TestResponse {
    let requested = app.post("/login/code").form([("email", email)]).await;
    let code = mail
        .queued::<LoginCode>()
        .last()
        .expect("a queued code")
        .mailable()
        .code
        .clone();

    app.post("/login")
        .with_cookies_from(&requested)
        .form([("code", code.as_str())])
        .await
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
async fn a_warning_link_works_once_and_for_a_week(app: Application) -> laravel::Result<()> {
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

    app.travel(8.days());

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
async fn a_warning_link_still_works_after_six_days(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let link = request_change(&app, &mail, &user, NEW).await;
    let revert = revert_link(&mail);
    app.post(&link).await;

    app.travel(6.days());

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
async fn a_new_request_deletes_the_requests_whose_links_all_expired(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    request_change(&app, &mail, &user, NEW).await;
    request_change(&app, &mail, &user, "countess@example.com").await;

    app.travel(8.days());
    request_change(&app, &mail, &user, "lovelace@example.org").await;

    app.assert_database_count("email_changes", 1).await;
    app.assert_database_has("email_changes", json!({ "new_email": "lovelace@example.org" }))
        .await;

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

    app.travel(7.days());
    assert_eq!(
        email_changes::check_reversion(&change, &revert_token)
            .await?
            .unwrap_err(),
        Rejected::Invalid
    );

    Ok(())
}
