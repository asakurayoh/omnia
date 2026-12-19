use app::models::{Locale, Setting, User};
use laravel::model::update;
use laravel::testing::prelude::*;

async fn with_google(client_id: &str, secret: &str) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings {
        google_client_id: client_id,
        google_client_secret: secret
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn administrators_see_the_settings(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;

    app.get("/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Settings/Edit")
        .equals("locale", "en")
        .equals("google.clientId", "123-abc.apps.googleusercontent.com")
        .equals("google.hasSecret", true)
        .equals("google.callbackUrl", Setting::google_callback_url())
        .missing("google.clientSecret");

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_change_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings").acting_as(&user).await.assert_forbidden();
    app.put("/settings/general")
        .acting_as(&user)
        .form([("locale", "fr")])
        .await
        .assert_forbidden();
    app.put("/settings/google")
        .acting_as(&user)
        .form([("client_id", "x"), ("client_secret", "y")])
        .await
        .assert_forbidden();
    app.delete("/settings/google").acting_as(&user).await.assert_forbidden();

    assert_eq!(Setting::current().await?.locale, Locale::En);

    Ok(())
}

#[laravel::test]
async fn administrators_change_the_language(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/settings/general")
        .acting_as(&admin)
        .form([("locale", "fr")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Settings/Edit")
        .equals("locale", "fr")
        .missing_flash("toast");

    assert_eq!(Setting::current().await?.locale, Locale::Fr);

    Ok(())
}

#[laravel::test]
async fn administrators_configure_google(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "123-abc.apps.googleusercontent.com"),
            ("client_secret", "first-secret"),
            ("domain", "Example.com"),
        ])
        .await
        .assert_redirect_to("/settings");

    let settings = Setting::current().await?;
    assert!(settings.has_google());
    assert_eq!(settings.google_domain.as_deref(), Some("example.com"));
    assert_eq!(
        settings.google_client_secret.as_deref().map(String::as_str),
        Some("first-secret")
    );

    Ok(())
}

#[laravel::test]
async fn an_empty_secret_keeps_the_saved_one(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google("123-abc.apps.googleusercontent.com", "kept-secret").await?;

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "456-def.apps.googleusercontent.com"),
            ("client_secret", ""),
        ])
        .await
        .assert_redirect_to("/settings");

    let settings = Setting::current().await?;
    assert_eq!(
        settings.google_client_id.as_deref(),
        Some("456-def.apps.googleusercontent.com")
    );
    assert_eq!(
        settings.google_client_secret.as_deref().map(String::as_str),
        Some("kept-secret")
    );

    Ok(())
}

#[laravel::test]
async fn a_first_client_needs_a_secret(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/settings/google")
        .acting_as(&admin)
        .form([("client_id", "123-abc.apps.googleusercontent.com")])
        .await
        .assert_invalid_messages(&[("client_secret", "errors.required")]);

    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn the_workspace_domain_must_be_a_domain(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "123-abc.apps.googleusercontent.com"),
            ("client_secret", "secret"),
            ("domain", "https://example.com"),
        ])
        .await
        .assert_invalid_messages(&[("domain", "errors.domain_invalid")]);

    Ok(())
}

#[laravel::test]
async fn an_empty_client_id_turns_google_off(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;

    app.put("/settings/google")
        .acting_as(&admin)
        .form([("client_id", "")])
        .await
        .assert_redirect_to("/settings");

    let settings = Setting::current().await?;
    assert!(!settings.has_google());
    assert!(settings.google_client_secret.is_none());

    Ok(())
}

#[laravel::test]
async fn administrators_turn_google_off(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;
    let mut settings = Setting::current().await?;
    update!(settings {
        google_domain: "example.com"
    })
    .await?;

    app.delete("/settings/google")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings");

    let settings = Setting::current().await?;
    assert!(!settings.has_google());
    assert!(settings.google_client_id.is_none());
    assert!(settings.google_client_secret.is_none());
    assert!(settings.google_domain.is_none());

    app.get("/login").await.assert_inertia().equals("googleEnabled", false);

    Ok(())
}

#[laravel::test]
async fn the_google_configure_command_saves_the_client(app: Application) -> laravel::Result<()> {
    app.command("google:configure")
        .expects_question("Client ID", "123-abc.apps.googleusercontent.com")
        .expects_password("Client secret", "command-secret")
        .expects_question("Google Workspace domain (optional)", "")
        .await
        .assert_successful()
        .assert_error_output_contains("/auth/google/callback");

    let settings = Setting::current().await?;
    assert!(settings.has_google());
    assert!(settings.google_domain.is_none());

    Ok(())
}

#[laravel::test]
async fn the_google_configure_command_turns_google_off_without_a_client_id(app: Application) -> laravel::Result<()> {
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;

    app.command("google:configure --client-id= --client-secret=x --domain=")
        .await
        .assert_successful()
        .assert_error_output_contains("turned off");

    assert!(!Setting::current().await?.has_google());

    Ok(())
}
