use app::actions::sign_in;
use app::mail::{ConfirmNewAddress, EmailAddressChanged, FromSite, SignInCode};
use app::models::User;
use app::support::locale::Locale;
use app::testing::{configure, install};
use laravel::db::{self, col};
use laravel::mail::{self, MailFake};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// The sessions are stored as in production: only the database tells whose they are.
fn create_with_stored_sessions() -> Application {
    configure().with_env("SESSION_DRIVER", "database").create()
}

const FIREFOX: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";

/// Sign in from a new browser, whose cookies the answer holds.
async fn sign_in(app: &Application, mail: &MailFake, user: &User, remember: bool) -> TestResponse {
    app.travel(61.seconds());
    let mut form = vec![("email", user.email.as_str())];
    if remember {
        form.push(("remember", "1"));
    }
    let browser = app.post("/login").form(form).await;
    let code = mail
        .sent::<FromSite<SignInCode>>()
        .last()
        .unwrap()
        .mailable()
        .email
        .code
        .clone();

    let signed_in = app
        .post("/login/code")
        .with_cookies_from(&browser)
        .header("user-agent", FIREFOX)
        .form([("code", &code)])
        .await;
    signed_in.assert_authenticated_as(user);

    signed_in
}

async fn is_signed_in(app: &Application, browser: &TestResponse) -> bool {
    app.get("/profile")
        .with_cookies_from(browser)
        .await
        .status()
        .is_success()
}

#[laravel::test(app = create_with_stored_sessions)]
async fn the_profile_lists_the_devices(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let sam = User::factory().create().await?;
    let mail = mail::fake();
    sign_in(&app, &mail, &sam, false).await;
    sign_in(&app, &mail, &ann, false).await;
    let current = sign_in(&app, &mail, &ann, false).await;

    app.get("/profile")
        .with_cookies_from(&current)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("devices", 2)
        .equals("devices.0.current", true)
        .equals("devices.1.current", false)
        .equals("devices.1.name", "Firefox · Linux");

    Ok(())
}

#[laravel::test(app = create_with_stored_sessions)]
async fn signing_out_the_other_devices_keeps_this_one(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let sam = User::factory().create().await?;
    let mail = mail::fake();
    let of_sam = sign_in(&app, &mail, &sam, true).await;
    let other = sign_in(&app, &mail, &ann, false).await;
    let remembered = sign_in(&app, &mail, &ann, true).await;
    let current = sign_in(&app, &mail, &ann, true).await;

    let answer = app.delete("/profile/sessions").with_cookies_from(&current).await;
    answer.assert_redirect_to("/profile").assert_authenticated_as(&ann);

    assert!(is_signed_in(&app, &answer).await);
    assert!(!is_signed_in(&app, &other).await);
    assert!(!is_signed_in(&app, &remembered).await);
    assert!(is_signed_in(&app, &of_sam).await);

    // This browser stays signed in once its session is over...
    app.travel(3.hours());
    assert!(is_signed_in(&app, &answer).await);

    Ok(())
}

#[laravel::test(app = create_with_stored_sessions)]
async fn a_browser_that_was_not_remembered_stays_so(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let current = sign_in(&app, &mail, &ann, false).await;

    app.delete("/profile/sessions")
        .with_cookies_from(&current)
        .await
        .assert_authenticated_as(&ann)
        .assert_cookie_missing("remember_web");

    Ok(())
}

#[laravel::test(app = create_with_stored_sessions)]
async fn undoing_a_change_of_address_ends_every_session(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let current = sign_in(&app, &mail, &ann, true).await;
    let other = sign_in(&app, &mail, &ann, true).await;
    app.post("/profile/email")
        .with_cookies_from(&current)
        .form([("email", "new@example.com")])
        .await;
    follow(
        &app,
        &current,
        &mail
            .queued::<FromSite<ConfirmNewAddress>>()
            .last()
            .unwrap()
            .mailable()
            .email
            .url,
    )
    .await;
    assert!(is_signed_in(&app, &current).await && is_signed_in(&app, &other).await);

    let undo = mail
        .queued::<FromSite<EmailAddressChanged>>()
        .last()
        .unwrap()
        .mailable()
        .email
        .undo_url
        .clone();
    let answer = follow(&app, &current, &undo).await;

    answer.assert_guest();
    app.get("/profile/email/undo")
        .with_cookies_from(&answer)
        .await
        .assert_inertia()
        .equals("result", "restored");
    for browser in [&answer, &current, &other] {
        assert!(!is_signed_in(&app, browser).await);
    }

    // Only the old address signs in...
    app.travel(61.seconds());
    let codes = mail.sent::<FromSite<SignInCode>>().len();
    sign_in::request("new@example.com", "192.0.2.1", false).await?.unwrap();
    assert_eq!(mail.sent::<FromSite<SignInCode>>().len(), codes);
    sign_in(&app, &mail, &ann, false).await;

    Ok(())
}

#[laravel::test(app = create_with_stored_sessions)]
async fn undoing_keeps_someone_else_signed_in(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let sam = User::factory().create().await?;
    let mail = mail::fake();
    let of_ann = sign_in(&app, &mail, &ann, false).await;
    let of_sam = sign_in(&app, &mail, &sam, false).await;
    app.post("/profile/email")
        .with_cookies_from(&of_ann)
        .form([("email", "new@example.com")])
        .await;
    follow(
        &app,
        &of_sam,
        &mail
            .queued::<FromSite<ConfirmNewAddress>>()
            .last()
            .unwrap()
            .mailable()
            .email
            .url,
    )
    .await;

    let undo = mail
        .queued::<FromSite<EmailAddressChanged>>()
        .last()
        .unwrap()
        .mailable()
        .email
        .undo_url
        .clone();
    follow(&app, &of_sam, &undo).await;

    assert!(is_signed_in(&app, &of_sam).await);
    assert!(!is_signed_in(&app, &of_ann).await);

    Ok(())
}

/// A session that a request in progress writes just after an undo, as a code checked just before does.
#[laravel::test(app = create_with_stored_sessions)]
async fn a_session_written_after_an_undo_signs_nobody_in(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let current = sign_in(&app, &mail, &ann, true).await;
    app.post("/profile/email")
        .with_cookies_from(&current)
        .form([("email", "new@example.com")])
        .await;
    follow(
        &app,
        &current,
        &mail
            .queued::<FromSite<ConfirmNewAddress>>()
            .last()
            .unwrap()
            .mailable()
            .email
            .url,
    )
    .await;
    let before = User::find_or_fail(ann.id).await?;
    let sessions = db::connection("postgres")?.table("sessions");
    let mine = sessions.clone().filter(col("user_id").eq(ann.id));
    let (id, payload): (String, String) = mine.select(["id", "payload"]).first_or_fail().await?;

    let undo = mail
        .queued::<FromSite<EmailAddressChanged>>()
        .last()
        .unwrap()
        .mailable()
        .email
        .undo_url
        .clone();
    app.post("/profile/email/undo")
        .form([("token", undo.split_once("?token=").unwrap().1)])
        .await;
    let row = db::values! { id: id, user_id: ann.id, payload: payload, last_activity: laravel::now().timestamp() };
    sessions.insert(row).await?;
    assert!(!is_signed_in(&app, &current).await);

    // The cookie of "Stay signed in" doesn't either, even with its token...
    let token = before.remember_token.unwrap().as_str().to_owned();
    let users = db::connection("postgres")?.table("users").filter(col("id").eq(ann.id));
    users.update(db::values! { remember_token: token }).await?;
    assert!(!is_signed_in(&app, &current).await);

    Ok(())
}

#[laravel::test(app = create_with_stored_sessions)]
async fn signing_out_the_other_devices_cancels_the_change_that_waits(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let current = sign_in(&app, &mail, &ann, false).await;
    app.post("/profile/email")
        .with_cookies_from(&current)
        .form([("email", "new@example.com")])
        .await;

    app.delete("/profile/sessions").with_cookies_from(&current).await;
    follow(
        &app,
        &current,
        &mail
            .queued::<FromSite<ConfirmNewAddress>>()
            .last()
            .unwrap()
            .mailable()
            .email
            .url,
    )
    .await;

    assert_eq!(User::find_or_fail(ann.id).await?.email, ann.email);

    Ok(())
}

/// Press the button of the page where this link leads.
async fn follow(app: &Application, browser: &TestResponse, url: &str) -> TestResponse {
    let path = &url[url.find("/profile").unwrap()..];
    let (address, token) = path.split_once("?token=").unwrap();

    app.post(address)
        .with_cookies_from(browser)
        .form([("token", token)])
        .await
}
