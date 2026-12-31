use app::actions::{sign_in, superadmins};
use app::jobs::SendSignInCode;
use app::mail::{FromSite, SignInCode};
use app::models::{SignInRequest, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, rebuild_database};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::{mail, queue, task};

#[laravel::test]
async fn the_right_can_be_given_and_taken_away(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let ann = create!(User::factory() { email: "ann@example.com" }).await?;

    app.command("superadmin:grant Ann@Example.com")
        .await
        .assert_successful()
        .assert_error_output_contains("ann@example.com");
    assert!(User::find_or_fail(ann.id).await?.superadmin);

    app.command("superadmin:revoke Ann@Example.com")
        .await
        .assert_successful();
    assert!(!User::find_or_fail(ann.id).await?.superadmin);

    Ok(())
}

#[laravel::test]
async fn the_right_needs_an_existing_account(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    for command in ["superadmin:grant", "superadmin:revoke"] {
        app.command(&format!("{command} nobody@example.com"))
            .await
            .assert_failed()
            .assert_error_output_contains("No account has the address nobody@example.com");
    }
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_last_superadmin_keeps_the_right(app: Application) -> laravel::Result<()> {
    let last = install(Locale::En).await?;

    app.command(&format!("superadmin:revoke {}", last.email))
        .await
        .assert_failed()
        .assert_error_output_contains("last superadmin");
    assert!(User::find_or_fail(last.id).await?.superadmin);

    Ok(())
}

#[laravel::test]
async fn revoking_someone_who_is_not_a_superadmin_changes_nothing(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let ann = User::factory().create().await?;

    app.command(&format!("superadmin:revoke {}", ann.email))
        .await
        .assert_successful();

    Ok(())
}

#[laravel::test]
async fn two_simultaneous_revocations_leave_one_superadmin() -> laravel::Result<()> {
    let app = create_committing("test_superadmins");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let sam = User::factory().superadmin().create().await?;

        let (first, second) = task::join!(superadmins::revoke(&ann.email), superadmins::revoke(&sam.email));

        assert!(first.is_ok() != second.is_ok());
        assert_eq!(User::query().filter(User::superadmin.eq(true)).count().await?, 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_rescue_code_signs_in_the_browser_that_asked(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let browser = app.post("/login").form([("email", &ann.email)]).await;
    let emailed = mail.sent::<FromSite<SignInCode>>()[0].mailable().email.code.clone();
    // Out of tries, and nearly expired...
    let mut request = SignInRequest::query().first_or_fail().await?;
    update!(request { tries: 5 }).await?;
    app.travel(9.minutes());

    let rescue = app.command(&format!("sign-in:code {}", ann.email.to_uppercase())).await;
    rescue.assert_successful();
    let code = rescue.output().trim().to_owned();

    app.travel(9.minutes());
    app.post("/login/code")
        .with_cookies_from(&browser)
        .form([("code", &emailed)])
        .await
        .assert_invalid(&["code"]);
    app.post("/login/code")
        .with_cookies_from(&browser)
        .form([("code", &code)])
        .await
        .assert_authenticated_as(&ann);

    Ok(())
}

#[laravel::test]
async fn a_rescue_needs_a_pending_request(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let command = format!("sign-in:code {}", ann.email);

    app.command(&command)
        .await
        .assert_failed()
        .assert_error_output_contains("Ask for a code in the browser first");

    app.post("/login").form([("email", &ann.email)]).await;
    app.travel(10.minutes());
    app.command(&command).await.assert_failed();

    Ok(())
}

#[laravel::test]
async fn a_rescue_is_for_superadmins_only(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let sam = User::factory().create().await?;
    app.post("/login").form([("email", &sam.email)]).await;

    let refused = app.command(&format!("sign-in:code {}", sam.email)).await;

    refused
        .assert_failed()
        .assert_error_output_contains("isn't a superadmin");
    assert_eq!(refused.output(), "");

    Ok(())
}

#[laravel::test]
async fn a_late_email_keeps_the_rescue_code(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();
    let queue = queue::fake();
    let request = sign_in::request(&ann.email, "192.0.2.1", false).await?.unwrap();
    queue.assert_pushed::<SendSignInCode>();
    let code = sign_in::rescue(&ann.email).await?;

    app.job(SendSignInCode { request_id: request.id })
        .await
        .assert_succeeded();

    mail.assert_nothing_sent();
    assert!(sign_in::verify(request.id, &code).await?.is_some());

    Ok(())
}
