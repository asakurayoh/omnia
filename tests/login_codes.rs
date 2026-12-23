use app::actions::login_codes::{self, Rejected};
use app::mail::LoginCode;
use app::models::{Locale, Setting, User};
use app::testing::{code_form, honeypot_fields, last_login_code, login_form};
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
    let response = app
        .post("/login/code")
        .form(&login_form(app, "Ada@Example.com").await)
        .await;
    let code = last_login_code(mail);

    (response, code)
}

#[laravel::test]
async fn users_receive_a_code_by_email(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();

    app.post("/login/code")
        .form(&login_form(&app, "Ada@Example.com").await)
        .await
        .assert_redirect_to("/login/code")
        .assert_session_has("login.email", EMAIL);

    mail.assert_queued_to::<LoginCode>(EMAIL);
    mail.assert_queued_where::<LoginCode>(|queued| queued.mailable().code.len() == 6);

    Ok(())
}

#[laravel::test]
async fn a_filled_honeypot_sends_the_form_back_without_email(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let [(trap, _), token] = honeypot_fields(&app.get("/login").await);

    app.post("/login/code")
        .from("/login")
        .form([("email".to_owned(), EMAIL.to_owned()), (trap, "Bot".to_owned()), token])
        .await
        .assert_redirect_to("/login")
        .assert_session_missing("login.email");

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_login_page_left_open_for_a_day_still_sends_a_code(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let fields = login_form(&app, EMAIL).await;

    app.travel(23.hours());

    app.post("/login/code")
        .form(&fields)
        .await
        .assert_redirect_to("/login/code");

    mail.assert_queued_to::<LoginCode>(EMAIL);

    Ok(())
}

#[laravel::test]
async fn a_form_without_the_honeypot_token_is_sent_back_without_email(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();

    app.post("/login/code")
        .from("/login")
        .form([("email", EMAIL)])
        .await
        .assert_redirect_to("/login")
        .assert_session_missing("login.email");

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn unknown_addresses_get_the_same_answer_but_no_email(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    let mail = mail::fake();

    app.post("/login/code")
        .form(&login_form(&app, "nobody@example.com").await)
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
async fn addresses_of_one_ipv6_network_share_the_limit_of_code_requests(_app: Application) -> laravel::Result<()> {
    let ask = async |ip: &str| login_codes::send(ip.parse().unwrap(), "stranger@example.com").await;

    for host in 1..=30 {
        assert_eq!(ask(&format!("2001:db8::{host}")).await?, Ok(()));
    }

    assert_eq!(ask("2001:db8::31").await?, Err(Rejected::TooManyAttempts));
    assert_eq!(ask("2001:db8:0:1::1").await?, Ok(()));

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

    assert_eq!(
        login_codes::redeem("127.0.0.1".parse().unwrap(), EMAIL, &code)
            .await?
            .unwrap_err(),
        Rejected::Invalid
    );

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
        .form(&login_form(&app, EMAIL).await)
        .await
        .assert_redirect_to("/login/code");
    app.post("/login/code")
        .form(&login_form(&app, EMAIL).await)
        .await
        .assert_redirect_to("/login/code");

    mail.assert_queued_times::<LoginCode>(1);

    app.travel(61.seconds());
    app.post("/login/code").form(&login_form(&app, EMAIL).await).await;

    mail.assert_queued_times::<LoginCode>(2);

    Ok(())
}

#[laravel::test]
async fn the_code_page_sends_another_code(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mail = mail::fake();
    let (response, _) = request_code(&app, &mail).await;

    app.travel(61.seconds());
    let page = app.get("/login/code").with_cookies_from(&response).await;

    app.post("/login/code")
        .with_cookies_from(&response)
        .form(code_form(&page, EMAIL))
        .await
        .assert_redirect_to("/login/code");

    mail.assert_queued_times::<LoginCode>(2);

    Ok(())
}

#[laravel::test]
async fn the_code_email_is_in_the_application_language(app: Application) -> laravel::Result<()> {
    ada().await?;
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;
    let mail = mail::fake();

    app.post("/login/code").form(&login_form(&app, EMAIL).await).await;

    mail.assert_queued_where::<LoginCode>(|queued| queued.subject().contains("Votre code de connexion"));

    Ok(())
}
