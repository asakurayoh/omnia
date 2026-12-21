use app::models::{Setting, User};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.get("/").await.assert_redirect_to("/login");
    app.get("/settings").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_login_page_offers_what_is_configured(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.get("/login?email=ada@example.com")
        .await
        .assert_inertia()
        .component("Auth/Login")
        .equals("googleEnabled", false)
        .equals("codeEnabled", true)
        .equals("email", "ada@example.com")
        .has("honeypot.token");

    let mut settings = Setting::current().await?;
    update!(settings {
        google_client_id: "123-abc.apps.googleusercontent.com",
        google_client_secret: "secret",
    })
    .await?;

    app.get("/login").await.assert_inertia().equals("googleEnabled", true);

    Ok(())
}

#[laravel::test]
async fn signed_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn signed_in_users_see_their_collection_with_their_summary(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Collection")
        .equals("auth.user.email", user.email.as_str())
        .equals(
            "auth.user.permissions",
            json!([
                "manage settings",
                "manage item types",
                "view activity log",
                "manage entity types"
            ]),
        )
        .missing("auth.user.provider_id");

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
