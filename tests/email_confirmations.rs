use app::mail::{ConfirmEmailChange, LoginCode};
use app::models::User;
use laravel::auth::social::Provider;
use laravel::db::{self, values};
use laravel::mail::{self, MailFake};
use laravel::model::create;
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

    let url = mail
        .queued::<ConfirmEmailChange>()
        .last()
        .expect("a queued confirmation link")
        .mailable()
        .url
        .clone();

    url[url.find("/email-confirmations/").expect("a confirmation path")..].to_owned()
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
        .component("Auth/ConfirmEmail")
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
