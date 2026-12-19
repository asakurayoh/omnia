use app::models::{Setting, User};
use laravel::auth::social::{self, Provider};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const EMAIL: &str = "ada@example.com";

async fn with_google(domain: Option<&str>) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings {
        google_client_id: "123-abc.apps.googleusercontent.com",
        google_client_secret: "secret",
        google_domain: domain,
    })
    .await?;

    Ok(())
}

async fn ada() -> laravel::Result<User> {
    create!(User::factory() { email: EMAIL }).await
}

#[laravel::test]
async fn google_sign_in_is_off_until_configured(app: Application) -> laravel::Result<()> {
    ada().await?;

    app.get("/auth/google/redirect").await.assert_not_found();
    app.get("/auth/google/callback").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn users_are_sent_to_google(app: Application) -> laravel::Result<()> {
    ada().await?;
    with_google(None).await?;
    let social = social::fake();

    app.get("/auth/google/redirect").await.assert_redirect();

    social.assert_redirected(Provider::GOOGLE);

    Ok(())
}

#[laravel::test]
async fn a_verified_google_address_signs_its_user_in_and_links_the_account(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    with_google(None).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("Ada@Example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.provider_id.as_deref(), Some("google-123"));

    Ok(())
}

#[laravel::test]
async fn a_linked_account_signs_in_even_after_its_address_changed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        email: EMAIL,
        provider: Provider::GOOGLE,
        provider_id: "google-123",
    })
    .await?;
    with_google(None).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("ada@new.example.com"),
    );

    app.get("/auth/google/callback").await.assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn unknown_google_addresses_are_refused(app: Application) -> laravel::Result<()> {
    ada().await?;
    with_google(None).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-999").verified_email("stranger@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "errors.google_unknown")
        .assert_guest();

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn unverified_google_addresses_are_refused(app: Application) -> laravel::Result<()> {
    ada().await?;
    with_google(None).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").unverified_email(EMAIL),
    );

    app.get("/auth/google/callback")
        .await
        .assert_session_has("status", "errors.google_unknown")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_address_linked_to_another_google_account_is_refused(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        email: EMAIL,
        provider: Provider::GOOGLE,
        provider_id: "google-123",
    })
    .await?;
    with_google(None).await?;
    let _social = social::fake().with(Provider::GOOGLE, social::User::fake("google-456").verified_email(EMAIL));

    app.get("/auth/google/callback").await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_workspace_domain_refuses_other_accounts(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    with_google(Some("example.com")).await?;

    let social = social::fake().with(Provider::GOOGLE, social::User::fake("google-123").verified_email(EMAIL));
    app.get("/auth/google/callback")
        .await
        .assert_session_has("status", "errors.google_domain")
        .assert_guest();
    drop(social);

    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .verified_email(EMAIL)
            .raw(json!({ "hd": "example.com" })),
    );
    app.get("/auth/google/callback").await.assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn cancelling_at_google_returns_to_the_login_page(app: Application) -> laravel::Result<()> {
    ada().await?;
    with_google(None).await?;
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
