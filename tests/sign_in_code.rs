use std::time::{Duration, Instant};

use app::actions::sign_in;
use app::mail::{FromSite, SignInCode};
use app::models::{SignInRequest, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, rebuild_database};
use laravel::mail::{self, MailFake};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{hash, queue, task};

const REFUSED: &str = "This code doesn't work. Check it, or ask for a new one.";

/// Ask for a code, and return the answer, which holds the cookies of the browser, with the code of the latest email.
async fn ask(app: &Application, mail: &MailFake, email: &str, remember: bool) -> (TestResponse, String) {
    let mut form = vec![("email", email)];
    if remember {
        form.push(("remember", "1"));
    }
    let browser = app.post("/login").form(form).await;
    browser.assert_redirect_to("/login/code");

    (browser, latest_code(mail))
}

fn latest_code(mail: &MailFake) -> String {
    let sent = mail.sent::<FromSite<SignInCode>>();

    sent.last().expect("a code was sent").mailable().email.code.clone()
}

async fn enter(app: &Application, browser: &TestResponse, code: &str) -> TestResponse {
    app.post("/login/code")
        .with_cookies_from(browser)
        .form([("code", code)])
        .await
}

/// Never the right code: the codes have no zero.
const WRONG: &str = "000000";

#[laravel::test]
async fn the_code_signs_in(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, false).await;

    app.get("/login/code")
        .with_cookies_from(&browser)
        .await
        .assert_ok()
        .assert_inertia()
        .component("SignIn/Code")
        .equals("email", &ann.email);

    enter(&app, &browser, &code)
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&ann)
        .assert_session_missing("sign_in_request");

    Ok(())
}

#[laravel::test]
async fn a_code_typed_in_lowercase_with_spaces_works(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, false).await;

    enter(
        &app,
        &browser,
        &format!(" {} {}\n", &code[..3], &code[3..]).to_lowercase(),
    )
    .await
    .assert_authenticated_as(&ann);

    Ok(())
}

#[laravel::test]
async fn a_wrong_code_is_refused(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, _) = ask(&app, &mail, &ann.email, false).await;

    enter(&app, &browser, WRONG)
        .await
        .assert_invalid_messages(&[("code", REFUSED)])
        .assert_session_missing("_old_input.code")
        .assert_guest();
    enter(&app, &browser, "").await.assert_invalid(&["code"]);

    Ok(())
}

#[laravel::test]
async fn an_expired_code_is_refused(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, false).await;

    app.travel(10.minutes());

    enter(&app, &browser, &code)
        .await
        .assert_invalid_messages(&[("code", REFUSED)])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_code_works_until_it_expires(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, false).await;

    app.travel(599.seconds());

    enter(&app, &browser, &code).await.assert_authenticated_as(&ann);

    Ok(())
}

#[laravel::test]
async fn a_used_code_is_refused(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, false).await;
    enter(&app, &browser, &code).await.assert_authenticated_as(&ann);

    // The cookies from before signing in belong to a session that no longer exists...
    let request = SignInRequest::query().first_or_fail().await?;
    app.post("/login/code")
        .with_session(json!({ "sign_in_request": request.id }))
        .form([("code", &code)])
        .await
        .assert_invalid_messages(&[("code", REFUSED)])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_replaced_code_is_refused(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (first, first_code) = ask(&app, &mail, &ann.email, false).await;
    app.travel(61.seconds());
    let (second, second_code) = ask(&app, &mail, &ann.email, false).await;

    enter(&app, &first, &first_code)
        .await
        .assert_invalid_messages(&[("code", REFUSED)]);
    enter(&app, &second, &second_code).await.assert_authenticated_as(&ann);

    Ok(())
}

#[laravel::test]
async fn the_right_code_is_refused_after_five_tries(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, false).await;

    for _ in 0..5 {
        enter(&app, &browser, WRONG).await.assert_invalid(&["code"]);
    }

    enter(&app, &browser, &code)
        .await
        .assert_invalid_messages(&[("code", REFUSED)])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_right_code_works_on_the_fifth_try(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, false).await;

    for _ in 0..4 {
        enter(&app, &browser, WRONG).await.assert_invalid(&["code"]);
    }

    enter(&app, &browser, &code).await.assert_authenticated_as(&ann);

    Ok(())
}

#[laravel::test]
async fn a_code_is_refused_in_another_browser(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (_, code) = ask(&app, &mail, &ann.email, false).await;

    app.post("/login/code")
        .form([("code", &code)])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    let (other, _) = ask(&app, &mail, "sam@example.com", false).await;
    enter(&app, &other, &code)
        .await
        .assert_invalid_messages(&[("code", REFUSED)])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_address_without_an_account_never_signs_in(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let browser = app.post("/login").form([("email", "unknown@example.com")]).await;

    enter(&app, &browser, "123456")
        .await
        .assert_invalid_messages(&[("code", REFUSED)]);

    // Even with the code that nobody received...
    let known = hash::make("K7MXR4").await?;
    SignInRequest::query().update().code_hash(known).await?;
    enter(&app, &browser, "K7MXR4")
        .await
        .assert_invalid_messages(&[("code", REFUSED)])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn two_simultaneous_uses_sign_in_once() -> laravel::Result<()> {
    let app = create_committing("test_sign_in_code");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let mail = mail::fake();
        let request = sign_in::request(&ann.email, "192.0.2.1", false).await?.unwrap();
        let code = latest_code(&mail);

        let (first, second) = task::try_join!(sign_in::verify(request.id, &code), sign_in::verify(request.id, &code))?;

        assert!(first.is_some() != second.is_some());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_code_page_without_a_request_leads_to_sign_in(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.get("/login/code").await.assert_redirect_to("/login");
    app.get("/login/code")
        .with_session(json!({ "sign_in_request": "01k7xrwx0e4cmfrgz8f5t0xfjn" }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_guest_returns_to_the_page_they_asked_for(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let guest = app.get("/?a=1&b=2").await;
    guest.assert_redirect_to("/login");

    let browser = app
        .post("/login")
        .with_cookies_from(&guest)
        .form([("email", &ann.email)])
        .await;

    enter(&app, &browser, &latest_code(&mail))
        .await
        .assert_redirect_contains("/?a=1&b=2");

    Ok(())
}

#[laravel::test]
async fn staying_signed_in_lasts_30_days(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, true).await;
    let signed_in = enter(&app, &browser, &code).await;
    signed_in.assert_cookie_present("remember_web");

    app.travel(29.days());
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_authenticated_as(&ann);

    app.travel(25.hours());
    app.get("/").with_cookies_from(&signed_in).await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn otherwise_the_session_ends_after_two_hours_or_with_the_browser(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, code) = ask(&app, &mail, &ann.email, false).await;
    let signed_in = enter(&app, &browser, &code).await;
    signed_in.assert_cookie_missing("remember_web");
    let name = format!("{}=", app.config().session.cookie);
    let cookies: Vec<_> = signed_in.headers().get_all("set-cookie").iter().collect();
    let session = cookies
        .iter()
        .find_map(|cookie| cookie.to_str().ok().filter(|cookie| cookie.starts_with(&name)))
        .expect("a session cookie");
    assert!(
        !session.to_lowercase().contains("max-age") && !session.to_lowercase().contains("expires"),
        "{session}"
    );

    app.travel(119.minutes());
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_authenticated_as(&ann);

    app.travel(121.minutes());
    app.get("/").with_cookies_from(&signed_in).await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn signing_out_ends_the_session_of_this_browser_only(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (phone, code) = ask(&app, &mail, &ann.email, true).await;
    let phone = enter(&app, &phone, &code).await;
    app.travel(61.seconds());
    let (computer, code) = ask(&app, &mail, &ann.email, true).await;
    let computer = enter(&app, &computer, &code).await;

    let signed_out = app.post("/logout").with_cookies_from(&computer).await;

    signed_out
        .assert_redirect_to("/login")
        .assert_guest()
        .assert_cookie_expired("remember_web");
    app.get("/login")
        .with_cookies_from(&signed_out)
        .await
        .assert_see_html(r#""clearHistory":true"#);
    app.get("/")
        .with_cookies_from(&phone)
        .await
        .assert_authenticated_as(&ann);

    Ok(())
}

#[laravel::test]
async fn a_guest_can_open_the_sign_out_address(app: Application) -> laravel::Result<()> {
    install(Locale::Fr).await?;

    app.post("/deconnexion").await.assert_redirect_to("/connexion");

    Ok(())
}

#[laravel::test]
async fn signed_in_people_skip_the_sign_in_pages(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    for page in ["/login", "/login/code"] {
        app.get(page).acting_as(&ann).await.assert_redirect_to("/");
    }

    Ok(())
}

#[laravel::test]
async fn there_is_no_sign_up(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.get("/register").acting_as(&ann).await.assert_not_found();
    app.post("/login").form([("email", "new@example.com")]).await;
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn tries_from_one_client_are_limited(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let (browser, _) = ask(&app, &mail, &ann.email, false).await;

    for _ in 0..20 {
        enter(&app, &browser, WRONG).await.assert_invalid(&["code"]);
    }

    enter(&app, &browser, WRONG).await.assert_status(429);

    Ok(())
}

fn with_slow_hashes() -> Application {
    app::testing::configure().with_env("BCRYPT_ROUNDS", "10").create()
}

#[laravel::test(app = with_slow_hashes)]
async fn a_try_takes_as_long_before_the_code_exists(_app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let _queue = queue::fake();
    let request = sign_in::request(&ann.email, "192.0.2.1", false).await?.unwrap();
    // Slow enough to measure: the tests otherwise use the fastest hash...
    let hashed = hash::make("123456").await?;
    // The shortest of a few, in case the computer is busy...
    let mut one_hash = Duration::MAX;
    for _ in 0..3 {
        let started = Instant::now();
        hash::check("654321", &hashed).await;
        one_hash = one_hash.min(started.elapsed());
    }

    let started = Instant::now();
    assert!(sign_in::verify(request.id, "123456").await?.is_none());

    assert!(started.elapsed() >= one_hash / 2, "no hash was computed");

    Ok(())
}

#[laravel::test]
async fn a_code_that_grows_in_capitals_is_refused_like_any_other(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let _queue = queue::fake();
    let browser = app.post("/login").form([("email", "ann@example.com")]).await;

    // 72 bytes, the most that a hash accepts, but 108 in capitals...
    enter(&app, &browser, &"\u{149}".repeat(36))
        .await
        .assert_invalid_messages(&[("code", REFUSED)]);
    assert_eq!(SignInRequest::query().first_or_fail().await?.tries, 1);

    Ok(())
}
