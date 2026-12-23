use app::actions::setup::{self, Rejected};
use app::models::{Locale, Setting, Unreadable, User, permissions};
use app::testing::{lose_app_key, with_google};
use laravel::model::update;
use laravel::testing::prelude::*;
use spatie_permission::HasRoles;

const TOKEN: &str = "4Q7PK2ZD9XWM";

async fn with_setup_token(token: &str) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings { setup_token: token }).await?;

    Ok(())
}

fn setup_form(token: &str, email: &str) -> [(&'static str, String); 4] {
    [
        ("locale", "fr".to_owned()),
        ("token", token.to_owned()),
        ("name", "Ada Lovelace".to_owned()),
        ("email", email.to_owned()),
    ]
}

#[laravel::test]
async fn every_page_leads_to_setup_until_an_administrator_exists(app: Application) {
    app.get("/").await.assert_redirect_to("/setup");
    app.get("/login").await.assert_redirect_to("/setup");
}

#[laravel::test]
async fn the_setup_page_opens_before_any_administrator_exists(app: Application) {
    app.get("/setup")
        .await
        .assert_inertia()
        .component("Setup/Create")
        .equals("completedEmail", json!(null));
}

#[laravel::test]
async fn setup_creates_the_administrator_and_sets_the_language(app: Application) -> laravel::Result<()> {
    with_setup_token(TOKEN).await?;

    let response = app
        .post("/setup")
        .form(setup_form("4q7p-k2zd-9xwm", "Ada@Example.com"))
        .await;

    response
        .assert_redirect_to("/setup")
        .assert_session_has("setup.completed_email", "ada@example.com");

    let admin = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("the administrator");
    assert!(admin.has_role(permissions::ADMIN).await?);
    assert_eq!(admin.name, "Ada Lovelace");
    assert!(admin.email_verified_at.is_some());

    let settings = Setting::current().await?;
    assert_eq!(settings.locale, Locale::Fr);
    assert!(settings.setup_token.is_none());

    app.get("/setup")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("Setup/Create")
        .equals("completedEmail", "ada@example.com");

    Ok(())
}

#[laravel::test]
async fn a_wrong_token_is_refused(app: Application) -> laravel::Result<()> {
    with_setup_token(TOKEN).await?;

    app.post("/setup")
        .from("/setup")
        .form(setup_form("WRONGTOKEN22", "ada@example.com"))
        .await
        .assert_redirect_back_with_errors(&["token"])
        .assert_invalid_messages(&[("token", "errors.token_invalid")]);

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn no_token_is_accepted_before_one_is_generated(app: Application) {
    app.post("/setup")
        .from("/setup")
        .form(setup_form(TOKEN, "ada@example.com"))
        .await
        .assert_invalid_messages(&[("token", "errors.token_invalid")]);

    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn token_guesses_are_throttled(app: Application) -> laravel::Result<()> {
    with_setup_token(TOKEN).await?;

    for _ in 0..5 {
        app.post("/setup")
            .form(setup_form("WRONGTOKEN22", "ada@example.com"))
            .await
            .assert_invalid_messages(&[("token", "errors.token_invalid")]);
    }

    app.post("/setup")
        .form(setup_form(TOKEN, "ada@example.com"))
        .await
        .assert_invalid_messages(&[("token", "errors.too_many_attempts")]);

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn addresses_of_one_ipv6_network_share_the_limit_of_token_guesses(_app: Application) -> laravel::Result<()> {
    with_setup_token(TOKEN).await?;
    let guess = async |ip: &str| setup::check_token(ip.parse().unwrap(), "WRONGTOKEN22").await;

    for host in 1..=5 {
        assert_eq!(guess(&format!("2001:db8::{host}")).await?, Err(Rejected::WrongToken));
    }

    assert_eq!(guess("2001:db8::6").await?, Err(Rejected::TooManyAttempts));
    assert_eq!(guess("2001:db8:0:1::1").await?, Err(Rejected::WrongToken));

    Ok(())
}

#[laravel::test]
async fn setup_is_closed_once_an_administrator_exists(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    with_setup_token(TOKEN).await?;

    app.get("/setup").await.assert_redirect_to("/login");

    app.post("/setup")
        .form(setup_form(TOKEN, "intruder@example.com"))
        .await
        .assert_redirect_to("/login");

    app.assert_database_missing("users", json!({ "email": "intruder@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_setup_token_command_shows_a_token(app: Application) -> laravel::Result<()> {
    app.command("setup:token").await.assert_successful();

    let first = Setting::current().await?.setup_token.expect("a token").to_string();
    assert_eq!(first.len(), 12);

    app.command("setup:token").await.assert_successful();
    assert_eq!(
        Setting::current().await?.setup_token.expect("a token").to_string(),
        first
    );

    app.command("setup:token --regenerate").await.assert_successful();
    assert_ne!(
        Setting::current().await?.setup_token.expect("a token").to_string(),
        first
    );

    Ok(())
}

#[laravel::test]
async fn the_setup_token_command_asks_to_regenerate_a_token_no_key_decrypts(app: Application) -> laravel::Result<()> {
    with_setup_token(TOKEN).await?;
    with_google(None).await?;
    lose_app_key().await?;

    app.command("setup:token")
        .await
        .assert_failed()
        .assert_error_output_contains("setup:token --regenerate");

    assert_eq!(Setting::saved().await?.setup_token()?, Some(Err(Unreadable)));

    Ok(())
}

#[laravel::test]
async fn the_setup_token_command_regenerates_a_token_no_key_decrypts(app: Application) -> laravel::Result<()> {
    with_setup_token(TOKEN).await?;
    with_google(None).await?;
    lose_app_key().await?;

    app.command("setup:token --regenerate").await.assert_successful();
    app.command("google:disable --force").await.assert_successful();

    let token = Setting::current().await?.setup_token.expect("a token").to_string();
    assert_ne!(token, TOKEN);
    app.post("/setup/token")
        .from("/setup")
        .form([("token", token)])
        .await
        .assert_redirect_to("/setup")
        .assert_valid(&["token"]);

    Ok(())
}

#[laravel::test]
async fn the_setup_token_command_refuses_once_setup_is_complete(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.command("setup:token")
        .await
        .assert_failed()
        .assert_error_output_contains("already complete");

    Ok(())
}

#[laravel::test]
async fn continue_checks_the_token_before_the_administrator_step(app: Application) -> laravel::Result<()> {
    with_setup_token(TOKEN).await?;

    app.post("/setup/token")
        .from("/setup")
        .form([("token", "4q7p-k2zd-9xwm")])
        .await
        .assert_redirect_to("/setup")
        .assert_valid(&["token"]);

    app.post("/setup/token")
        .from("/setup")
        .form([("token", "WRONGTOKEN22")])
        .await
        .assert_invalid_messages(&[("token", "errors.token_invalid")]);

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn token_checks_and_setup_share_the_attempt_limit(app: Application) -> laravel::Result<()> {
    with_setup_token(TOKEN).await?;

    for _ in 0..5 {
        app.post("/setup/token").form([("token", "WRONGTOKEN22")]).await;
    }

    app.post("/setup/token")
        .form([("token", TOKEN)])
        .await
        .assert_invalid_messages(&[("token", "errors.too_many_attempts")]);
    app.post("/setup")
        .form(setup_form(TOKEN, "ada@example.com"))
        .await
        .assert_invalid_messages(&[("token", "errors.too_many_attempts")]);

    Ok(())
}

#[laravel::test]
async fn token_checks_stop_once_setup_is_complete(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.post("/setup/token")
        .form([("token", TOKEN)])
        .await
        .assert_redirect_to("/login");

    Ok(())
}
