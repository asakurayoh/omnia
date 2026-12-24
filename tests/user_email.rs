use app::models::User;
use app::testing::{copy_sessions, request_change, restore_sessions, revert_link, sign_in};
use laravel::auth::RememberToken;
use laravel::auth::social::Provider;
use laravel::db::{self, values};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

const OLD: &str = "ada@example.com";
const NEW: &str = "lovelace@example.com";

async fn ada() -> laravel::Result<User> {
    create!(User::factory() {
        name: "Ada Lovelace",
        email: OLD,
        provider: Provider::GOOGLE,
        provider_id: "google-ada",
        remember_token: RememberToken::from("ada-remember-token"),
    })
    .await
}

#[laravel::test]
async fn the_user_email_command_changes_the_email_once_confirmed(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let other = create!(User::factory() { email: "grace@example.com" }).await?;
    for (id, owner) in [("ada-phone", &user.id), ("grace-laptop", &other.id)] {
        db::table("sessions")
            .insert(values! { id: id, user_id: owner, payload: "", last_activity: laravel::now() })
            .await?;
    }

    app.command(&format!("user:email {OLD} {NEW}"))
        .expects_confirmation("Change the email of Ada Lovelace?", true)
        .await
        .assert_successful()
        .assert_error_output_contains("Ada Lovelace now signs in with lovelace@example.com.");

    // The lost Google account must not sign in anymore...
    app.assert_database_has(
        "users",
        json!({ "id": user.id, "email": NEW, "provider": null, "provider_id": null, "remember_token": null }),
    )
    .await;
    app.assert_database_missing("sessions", json!({ "id": "ada-phone" }))
        .await;
    app.assert_database_has("sessions", json!({ "id": "grace-laptop" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_user_email_command_changes_nothing_when_declined(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.command(&format!("user:email {OLD} {NEW}"))
        .expects_confirmation("Change the email of Ada Lovelace?", false)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Nothing was changed.");

    app.assert_database_has(
        "users",
        json!({ "id": user.id, "email": OLD, "provider_id": "google-ada" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_user_email_command_skips_the_confirmation_with_force(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.command("user:email --force ADA@Example.com Lovelace@Example.com")
        .await
        .assert_successful();

    app.assert_database_has("users", json!({ "id": user.id, "email": NEW }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_user_email_command_voids_the_links_of_the_account(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let confirm = request_change(&app, &mail, &user, "pending@example.com").await;
    let revert = revert_link(&mail);

    app.command(&format!("user:email --force {OLD} {NEW}"))
        .await
        .assert_successful();

    app.get(&confirm).await.assert_inertia().equals("problem", "invalid");
    app.get(&revert).await.assert_inertia().equals("problem", "invalid");

    Ok(())
}

#[laravel::test]
async fn the_user_email_command_needs_an_account_with_the_current_email(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.command(&format!("user:email --force grace@example.com {NEW}"))
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("No account uses grace@example.com.")
        .assert_error_output_contains("Nothing was changed.");

    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;
    app.assert_database_missing("users", json!({ "email": NEW })).await;

    Ok(())
}

#[laravel::test]
async fn the_user_email_command_refuses_an_email_another_account_uses(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    create!(User::factory() { email: NEW }).await?;

    app.command(&format!("user:email --force {OLD} {NEW}"))
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Another account already uses lovelace@example.com.")
        .assert_error_output_contains("Nothing was changed.");

    app.assert_database_has(
        "users",
        json!({ "id": user.id, "email": OLD, "provider_id": "google-ada" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_user_email_command_refuses_an_invalid_email(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.command(&format!("user:email --force {OLD} lovelace"))
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("\"lovelace\" is not a valid email address.")
        .assert_error_output_contains("Nothing was changed.");

    app.assert_database_has("users", json!({ "id": user.id, "email": OLD }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_user_email_command_says_when_the_account_already_uses_the_email(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.command(&format!("user:email --force {OLD} {OLD}"))
        .await
        .assert_successful()
        .assert_error_output_contains("The account already uses ada@example.com.");

    app.assert_database_has("users", json!({ "id": user.id, "provider_id": "google-ada" }))
        .await;

    Ok(())
}

#[laravel::test(app = app::testing::database_sessions)]
async fn a_session_saved_after_the_user_email_command_is_refused(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let signed_in = sign_in(&app, &mail, OLD).await;
    copy_sessions().await?;

    app.command(&format!("user:email --force {OLD} {NEW}"))
        .await
        .assert_successful();
    restore_sessions().await?;

    app.assert_database_has("sessions", json!({ "user_id": user.id })).await;
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/login");

    Ok(())
}
