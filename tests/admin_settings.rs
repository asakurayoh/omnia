use app::models::{Locale, Setting, User};
use laravel::http::client::{self, HttpFake};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

const GOOGLE_TOKEN_URL: &str = "oauth2.googleapis.com/token";

async fn with_google(client_id: &str, secret: &str) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings {
        google_client_id: client_id,
        google_client_secret: secret
    })
    .await?;

    Ok(())
}

/// Google's answer to the made-up code, as it gives it to a client it knows.
fn google_accepts() -> HttpFake {
    google_answers(400, "invalid_grant", "Malformed auth code.")
}

fn google_answers(status: u16, error: &str, description: &str) -> HttpFake {
    client::fake().with(
        GOOGLE_TOKEN_URL,
        client::response()
            .status(status)
            .json(json!({ "error": error, "error_description": description })),
    )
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
    let google = google_accepts();

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "123-abc.apps.googleusercontent.com"),
            ("client_secret", "first-secret"),
            ("domain", "Example.com"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Settings/Edit")
        .flash("toast.message", "settings.google_saved");

    let settings = Setting::current().await?;
    assert!(settings.has_google());
    assert_eq!(settings.google_domain.as_deref(), Some("example.com"));
    assert_eq!(
        settings.google_client_secret.as_deref().map(String::as_str),
        Some("first-secret")
    );

    let callback_url = Setting::google_callback_url();
    google.assert_sent_count(1);
    google.assert_sent(|request| {
        let data = request.data();

        request.url() == "https://oauth2.googleapis.com/token"
            && data["client_id"] == "123-abc.apps.googleusercontent.com"
            && data["client_secret"] == "first-secret"
            && data["grant_type"] == "authorization_code"
            && data["redirect_uri"] == callback_url.as_str()
    });

    Ok(())
}

#[laravel::test]
async fn a_redirect_uri_missing_from_the_client_does_not_stop_the_save(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let _google = google_answers(400, "redirect_uri_mismatch", "Bad Request");

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "123-abc.apps.googleusercontent.com"),
            ("client_secret", "secret"),
        ])
        .await
        .assert_redirect_to("/settings");

    assert!(Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn credentials_google_refuses_are_not_saved(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let _google = google_answers(401, "invalid_client", "Unauthorized");

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "123-abc.apps.googleusercontent.com"),
            ("client_secret", "wrong-secret"),
        ])
        .await
        .assert_invalid_messages(&[("client_secret", "errors.google_secret_wrong")]);

    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn a_client_id_google_does_not_know_is_not_saved(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let _google = google_answers(401, "invalid_client", "The OAuth client was not found.");

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "999-zzz.apps.googleusercontent.com"),
            ("client_secret", "secret"),
        ])
        .await
        .assert_invalid_messages(&[("client_id", "errors.google_client_unknown")]);

    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn nothing_is_saved_while_google_cannot_be_reached(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    for answer in [
        client::failed_connection(),
        client::response().status(503).body("Service Unavailable").into(),
        client::response().status(400).body("<html>Bad Request</html>").into(),
    ] {
        let _google = client::fake().with(GOOGLE_TOKEN_URL, answer);

        app.put("/settings/google")
            .acting_as(&admin)
            .form([
                ("client_id", "123-abc.apps.googleusercontent.com"),
                ("client_secret", "secret"),
            ])
            .await
            .assert_invalid_messages(&[("client_id", "errors.google_unreachable")]);
    }

    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn a_client_id_must_look_like_a_google_one(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let google = client::fake();

    app.put("/settings/google")
        .acting_as(&admin)
        .form([("client_id", "123-abc"), ("client_secret", "secret")])
        .await
        .assert_invalid_messages(&[("client_id", "errors.google_client_id_format")]);

    google.assert_nothing_sent();
    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn an_empty_secret_keeps_the_saved_one(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google("123-abc.apps.googleusercontent.com", "kept-secret").await?;
    let google = google_accepts();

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

    google.assert_sent(|request| {
        request.data()["client_id"] == "456-def.apps.googleusercontent.com"
            && request.data()["client_secret"] == "kept-secret"
    });

    Ok(())
}

#[laravel::test]
async fn a_first_client_needs_a_secret(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let google = client::fake();

    app.put("/settings/google")
        .acting_as(&admin)
        .form([("client_id", "123-abc.apps.googleusercontent.com")])
        .await
        .assert_invalid_messages(&[("client_secret", "errors.required")]);

    google.assert_nothing_sent();

    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn the_workspace_domain_must_be_a_domain(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let google = client::fake();

    app.put("/settings/google")
        .acting_as(&admin)
        .form([
            ("client_id", "123-abc.apps.googleusercontent.com"),
            ("client_secret", "secret"),
            ("domain", "https://example.com"),
        ])
        .await
        .assert_invalid_messages(&[("domain", "errors.domain_invalid")]);

    google.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_secret_needs_a_client_id(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;
    let google = client::fake();

    app.put("/settings/google")
        .acting_as(&admin)
        .form([("client_id", ""), ("client_secret", "new-secret")])
        .await
        .assert_invalid_messages(&[("client_id", "errors.required")]);

    let settings = Setting::current().await?;
    assert_eq!(
        settings.google_client_id.as_deref(),
        Some("123-abc.apps.googleusercontent.com")
    );
    assert_eq!(
        settings.google_client_secret.as_deref().map(String::as_str),
        Some("secret")
    );
    google.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_domain_needs_a_client_id(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;
    let google = client::fake();

    app.put("/settings/google")
        .acting_as(&admin)
        .form([("client_id", ""), ("domain", "example.com")])
        .await
        .assert_invalid_messages(&[("client_id", "errors.required")]);

    assert!(Setting::current().await?.has_google());
    google.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn an_empty_client_id_turns_google_off(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;
    let google = client::fake();

    app.put("/settings/google")
        .acting_as(&admin)
        .form([("client_id", "")])
        .await
        .assert_redirect_to("/settings");

    let settings = Setting::current().await?;
    assert!(!settings.has_google());
    assert!(settings.google_client_secret.is_none());
    google.assert_nothing_sent();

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
    let google = google_accepts();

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
    google.assert_sent(|request| request.data()["client_secret"] == "command-secret");

    Ok(())
}

#[laravel::test]
async fn the_google_configure_command_refuses_credentials_google_refuses(app: Application) -> laravel::Result<()> {
    let _google = google_answers(401, "invalid_client", "Unauthorized");

    app.command("google:configure --client-id=123-abc.apps.googleusercontent.com --client-secret=wrong --domain=")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Google refused this client secret.")
        .assert_error_output_contains("Nothing was saved.");

    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn the_google_configure_command_needs_a_client_id(app: Application) -> laravel::Result<()> {
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;
    let google = client::fake();

    app.command("google:configure --client-id= --client-secret=x --domain=")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("google:disable");

    assert!(Setting::current().await?.has_google());
    google.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_google_disable_command_turns_google_off_once_confirmed(app: Application) -> laravel::Result<()> {
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;

    app.command("google:disable")
        .expects_confirmation("Turn Google sign-in off?", true)
        .await
        .assert_successful()
        .assert_error_output_contains("turned off");

    let settings = Setting::current().await?;
    assert!(!settings.has_google());
    assert_eq!(settings.google_client_id, None);

    Ok(())
}

#[laravel::test]
async fn the_google_disable_command_changes_nothing_when_declined(app: Application) -> laravel::Result<()> {
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;

    app.command("google:disable")
        .expects_confirmation("Turn Google sign-in off?", false)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Nothing was changed.");

    assert!(Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn the_google_disable_command_skips_the_confirmation_with_force(app: Application) -> laravel::Result<()> {
    with_google("123-abc.apps.googleusercontent.com", "secret").await?;

    app.command("google:disable --force").await.assert_successful();

    assert!(!Setting::current().await?.has_google());

    Ok(())
}

#[laravel::test]
async fn the_google_disable_command_says_when_google_is_already_off(app: Application) -> laravel::Result<()> {
    app.command("google:disable")
        .await
        .assert_successful()
        .assert_error_output_contains("already turned off");

    Ok(())
}

#[laravel::test]
async fn the_google_configure_command_needs_a_secret(app: Application) -> laravel::Result<()> {
    let google = client::fake();

    app.command("google:configure --client-id=123-abc.apps.googleusercontent.com --client-secret= --domain=")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("needs a client secret");

    assert!(!Setting::current().await?.has_google());
    google.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_google_configure_command_needs_a_secret_even_when_one_is_saved(app: Application) -> laravel::Result<()> {
    with_google("123-abc.apps.googleusercontent.com", "saved-secret").await?;
    let google = client::fake();

    app.command("google:configure --client-id=456-def.apps.googleusercontent.com --client-secret= --domain=")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("needs a client secret");

    let settings = Setting::current().await?;
    assert_eq!(
        settings.google_client_id.as_deref(),
        Some("123-abc.apps.googleusercontent.com")
    );
    google.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_google_configure_command_checks_the_domain(app: Application) -> laravel::Result<()> {
    let google = client::fake();

    app.command(
        "google:configure --client-id=123-abc.apps.googleusercontent.com --client-secret=secret --domain=admin@example.com",
    )
    .await
    .assert_exit_code(1)
    .assert_error_output_contains("Enter a domain only, like example.com.")
    .assert_error_output_contains("Nothing was saved.");

    assert!(!Setting::current().await?.has_google());
    google.assert_nothing_sent();

    Ok(())
}
