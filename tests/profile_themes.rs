use app::models::{Theme, User};
use app::testing::last_activity;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

async fn ada() -> laravel::Result<User> {
    create!(User::factory() { name: "Ada", email: "ada@example.com" }).await
}

#[laravel::test]
async fn a_new_user_follows_the_device(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    assert_eq!(user.theme, Theme::System);
    app.assert_database_has("users", json!({ "id": user.id, "theme": "system" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_choose_their_own_theme_only(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let grace = create!(User::factory() { email: "grace@example.com" }).await?;

    app.put("/profile/theme")
        .acting_as(&user)
        .from("/item-types")
        .form([("theme", "dark")])
        .await
        .assert_redirect_to("/item-types");

    app.assert_database_has("users", json!({ "id": user.id, "theme": "dark" }))
        .await;
    app.assert_database_has("users", json!({ "id": grace.id, "theme": "system" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn only_the_three_themes_are_accepted(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.put("/profile/theme")
        .acting_as(&user)
        .form([("theme", "sepia")])
        .await
        .assert_invalid_messages(&[("theme", "errors.invalid")]);

    app.assert_database_has("users", json!({ "id": user.id, "theme": "system" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_sign_in(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.put("/profile/theme")
        .form([("theme", "dark")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_has("users", json!({ "id": user.id, "theme": "system" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_new_theme_is_logged_as_its_user(app: Application) -> laravel::Result<()> {
    let user = ada().await?;

    app.put("/profile/theme")
        .acting_as(&user)
        .form([("theme", "dark")])
        .await
        .assert_redirect();

    let logged = last_activity().await?;
    assert_eq!(logged.log_name.as_deref(), Some("users"));
    assert_eq!(logged.event.as_deref(), Some("updated"));
    assert_eq!(logged.causer_id.as_deref(), Some(user.id.to_string().as_str()));
    assert_eq!(
        logged.attribute_changes,
        json!({ "old": { "theme": "system" }, "attributes": { "theme": "dark" } })
    );

    Ok(())
}

#[laravel::test]
async fn every_page_knows_the_theme(app: Application) -> laravel::Result<()> {
    let mut user = ada().await?;
    update!(user { theme: Theme::Light }).await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.theme", "light");

    Ok(())
}

#[laravel::test]
async fn the_page_applies_the_theme_before_its_scripts(app: Application) -> laravel::Result<()> {
    let mut user = ada().await?;
    update!(user { theme: Theme::Dark }).await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see_in_order(&[r#"data-theme="dark""#, "<script>"]);

    Ok(())
}

#[laravel::test]
async fn signed_out_pages_follow_the_device(app: Application) -> laravel::Result<()> {
    ada().await?;

    app.get("/login").await.assert_ok().assert_dont_see("data-theme=");

    Ok(())
}
