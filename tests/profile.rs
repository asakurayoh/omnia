use app::mail::{ConfirmEmailChange, EmailChangeRequested};
use app::models::{Locale, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn ada() -> laravel::Result<User> {
    create!(User::factory() { name: "Ada", email: "ada@example.com" }).await
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    ada().await?;

    app.get("/profile").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_profile_shows_the_name_and_email(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Profile/Edit")
        .equals("appName", laravel::config().app.name.clone())
        .equals("name", "Ada")
        .equals("email", "ada@example.com")
        .equals("pendingEmail", json!(null))
        .equals("emailChangeable", true);

    Ok(())
}

#[laravel::test]
async fn the_name_changes_at_once_without_any_email(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "Ada Lovelace"), ("email", "Ada@Example.com")])
        .await
        .assert_redirect_to("/profile");

    app.assert_database_has(
        "users",
        json!({ "id": user.id, "name": "Ada Lovelace", "email": "ada@example.com" }),
    )
    .await;
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_new_email_waits_for_the_link_sent_to_it(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "Ada"), ("email", "Lovelace@Example.com")])
        .await
        .assert_redirect_to("/profile");

    mail.assert_queued_to::<ConfirmEmailChange>("lovelace@example.com");
    mail.assert_queued_to::<EmailChangeRequested>("ada@example.com");
    mail.assert_queued_where::<EmailChangeRequested>(|queued| queued.mailable().email == "lovelace@example.com");
    app.assert_database_has("users", json!({ "id": user.id, "email": "ada@example.com" }))
        .await;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("pendingEmail", "lovelace@example.com");

    Ok(())
}

#[laravel::test]
async fn an_email_of_another_user_is_refused(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    create!(User::factory() { email: "grace@example.com" }).await?;
    let mail = mail::fake();

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "Ada"), ("email", "Grace@example.com")])
        .await
        .assert_invalid_messages(&[("email", "errors.email_taken")]);

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn email_changes_are_limited_to_five_an_hour(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();

    for attempt in 0..5 {
        let email = format!("new{attempt}@example.com");
        app.put("/profile")
            .acting_as(&user)
            .form([("name", "Ada"), ("email", email.as_str())])
            .await
            .assert_redirect_to("/profile");
    }

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "Ada"), ("email", "new5@example.com")])
        .await
        .assert_invalid_messages(&[("email", "errors.too_many_attempts")]);

    mail.assert_queued_times::<ConfirmEmailChange>(5);

    Ok(())
}

#[laravel::test]
async fn a_pending_change_can_be_cancelled(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let _mail = mail::fake();

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "Ada"), ("email", "lovelace@example.com")])
        .await;

    app.delete("/profile/pending-email")
        .acting_as(&user)
        .await
        .assert_redirect_to("/profile");

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("pendingEmail", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_emails_render_in_the_application_language(_app: Application) -> laravel::Result<()> {
    let confirm = mail::render(ConfirmEmailChange::new("https://omnia.test/link", Locale::Fr))?;
    assert!(
        confirm
            .html()
            .is_some_and(|html| html.contains("https://omnia.test/link"))
    );
    assert!(confirm.subject().contains("Confirmez votre nouveau courriel"));
    assert!(
        confirm.html().is_some_and(|html| html.contains("confirmez-la\u{a0}:")),
        "French emails keep the colon with its word"
    );

    let warning = mail::render(EmailChangeRequested::new(
        "lovelace@example.com",
        "https://omnia.test/undo",
        Locale::En,
    ))?;
    assert!(
        warning
            .html()
            .is_some_and(|html| html.contains("lovelace@example.com") && html.contains("https://omnia.test/undo"))
    );

    Ok(())
}
