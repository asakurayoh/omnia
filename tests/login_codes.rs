use app::actions::login_codes::{self, Rejected};
use app::mail::LoginCode;
use app::models::{Locale, Setting, User};
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const EMAIL: &str = "ada@example.com";

async fn ada() -> laravel::Result<User> {
    create!(User::factory() { email: EMAIL }).await
}

/// Ask for a code, and return the response (carrying the session) with the code that was emailed.
async fn request_code(app: &Application, mail: &mail::MailFake) -> (TestResponse, String) {
    let response = app.post("/login/code").form([("email", "Ada@Example.com")]).await;
    let code = mail
        .queued::<LoginCode>()
        .last()
        .expect("a queued code")
        .mailable()
        .code
        .clone();

    (response, code)
}

#[laravel::test]
async fn users_receive_a_code_by_email(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();

    app.post("/login/code")
        .form([("email", "Ada@Example.com")])
        .await
        .assert_redirect_to("/login/code")
        .assert_session_has("login.email", EMAIL);

    mail.assert_queued_to::<LoginCode>(EMAIL);
    mail.assert_queued_where::<LoginCode>(|queued| queued.mailable().code.len() == 6);

    Ok(())
}

#[laravel::test]
async fn unknown_addresses_get_the_same_answer_but_no_email(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    let mail = mail::fake();

    app.post("/login/code")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect_to("/login/code")
        .assert_session_has("login.email", "nobody@example.com");

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_code_page_needs_an_address(app: Application) -> laravel::Result<()> {
    ada().await?;

    app.get("/login/code").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_code_page_counts_down_to_the_next_code(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let (response, _) = request_code(&app, &mail).await;

    app.get("/login/code")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("Auth/VerifyCode")
        .equals("email", EMAIL)
        .equals("expiresInMinutes", 10)
        .satisfies("resendIn", |seconds: u64| (55..=60).contains(&seconds));

    Ok(())
}

#[laravel::test]
async fn the_emailed_code_signs_the_user_in(app: Application) -> laravel::Result<()> {
    let user = ada().await?;
    let mail = mail::fake();
    let (response, code) = request_code(&app, &mail).await;

    app.post("/login")
        .with_cookies_from(&response)
        .form([("code", code.to_lowercase())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_code_works_only_once(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let (response, code) = request_code(&app, &mail).await;

    app.post("/login")
        .with_cookies_from(&response)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/");

    assert_eq!(login_codes::redeem(EMAIL, &code).await?.unwrap_err(), Rejected::Invalid);

    Ok(())
}

#[laravel::test]
async fn codes_expire_after_ten_minutes(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let (response, code) = request_code(&app, &mail).await;

    app.travel(11.minutes());

    app.post("/login")
        .with_cookies_from(&response)
        .form([("code", code.as_str())])
        .await
        .assert_invalid_messages(&[("code", "errors.code_invalid")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn five_wrong_codes_discard_the_code(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let (response, code) = request_code(&app, &mail).await;

    for _ in 0..5 {
        app.post("/login")
            .with_cookies_from(&response)
            .form([("code", "ZZZZZZ")])
            .await
            .assert_invalid_messages(&[("code", "errors.code_invalid")]);
    }

    app.post("/login")
        .with_cookies_from(&response)
        .form([("code", code.as_str())])
        .await
        .assert_invalid_messages(&[("code", "errors.code_attempts")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn codes_are_sent_at_most_once_a_minute(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();

    app.post("/login/code")
        .form([("email", EMAIL)])
        .await
        .assert_redirect_to("/login/code");
    app.post("/login/code")
        .form([("email", EMAIL)])
        .await
        .assert_redirect_to("/login/code");

    mail.assert_queued_times::<LoginCode>(1);

    app.travel(61.seconds());
    app.post("/login/code").form([("email", EMAIL)]).await;

    mail.assert_queued_times::<LoginCode>(2);

    Ok(())
}

#[laravel::test]
async fn the_code_email_is_in_the_application_language(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;
    let mail = mail::fake();

    app.post("/login/code").form([("email", EMAIL)]).await;

    mail.assert_queued_where::<LoginCode>(|queued| queued.subject().contains("Votre code de connexion"));

    Ok(())
}
