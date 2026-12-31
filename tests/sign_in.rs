use app::actions::sign_in::new_code;
use app::jobs::SendSignInCode;
use app::mail::{FromSite, SignInCode};
use app::models::{SignInRequest, User};
use app::support::locale::Locale;
use app::testing::install;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{db, mail, queue};

#[laravel::test]
async fn a_known_address_gets_a_code_by_email(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::Fr).await?;
    let mail = mail::fake();

    app.post("/connexion")
        .form([("email", &ann.email)])
        .await
        .assert_redirect_to("/connexion/code")
        .assert_session_present("sign_in_request");

    mail.assert_sent_where::<FromSite<SignInCode>>(|sent| {
        let code = &sent.mailable().email.code;
        sent.has_to(&ann.email)
            && sent.subject() == "Ton code de connexion à Omnia"
            && code.len() == 6
            && sent.html().is_some_and(|html| html.contains(code))
            && sent.text().is_some_and(|text| text.contains(code))
    });

    Ok(())
}

#[laravel::test]
async fn an_unknown_address_gets_the_same_answer_and_no_email(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let mail = mail::fake();

    app.post("/login")
        .form([("email", "unknown@example.com")])
        .await
        .assert_redirect_to("/login/code")
        .assert_session_present("sign_in_request");

    mail.assert_nothing_sent();
    // The code exists all the same, so that checking a wrong one takes as long...
    let request = SignInRequest::query().first_or_fail().await?;
    assert!(request.code_hash.is_some());

    Ok(())
}

#[laravel::test]
async fn the_page_does_the_same_work_for_every_address(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let queue = queue::fake();

    app.post("/login").form([("email", &ann.email)]).await;
    app.post("/login").form([("email", "unknown@example.com")]).await;

    queue.assert_pushed_times::<SendSignInCode>(2);

    Ok(())
}

#[laravel::test]
async fn the_address_ignores_capitals_and_spaces(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let ann = create!(User::factory() { email: "ann@example.com" }).await?;
    let mail = mail::fake();

    app.post("/login").form([("email", "  Ann@Example.COM ")]).await;

    mail.assert_sent_to::<FromSite<SignInCode>>(&ann);

    Ok(())
}

#[laravel::test]
async fn an_invalid_address_is_refused(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.post("/login")
        .form([("email", "ann@")])
        .await
        .assert_invalid(&["email"]);
    app.post("/login").await.assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn the_addresses_follow_the_language_of_the_main_site_in_french(app: Application) -> laravel::Result<()> {
    install(Locale::Fr).await?;

    app.get("/connexion")
        .await
        .assert_ok()
        .assert_inertia()
        .component("SignIn/Email")
        .equals("addresses.signIn", "/connexion");
    app.get("/login").await.assert_redirect_to("/connexion");
    app.get("/login?x=1").await.assert_redirect_to("/connexion?x=1");

    Ok(())
}

#[laravel::test]
async fn the_addresses_follow_the_language_of_the_main_site_in_english(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.get("/login").await.assert_ok();
    app.get("/connexion?x=1").await.assert_redirect_to("/login?x=1");

    Ok(())
}

#[laravel::test]
async fn a_new_request_closes_the_previous_one(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.post("/login").form([("email", "ann@example.com")]).await;
    app.travel(61.seconds());
    app.post("/login").form([("email", "ann@example.com")]).await;

    let requests = SignInRequest::query().order_by(SignInRequest::created_at).get().await?;
    assert_eq!(
        requests
            .iter()
            .map(|request| request.closed_at.is_some())
            .collect::<Vec<_>>(),
        [true, false]
    );

    Ok(())
}

#[laravel::test]
async fn requests_are_deleted_after_a_day(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.post("/login").form([("email", "ann@example.com")]).await;
    app.travel(25.hours());
    app.post("/login").form([("email", "sam@example.com")]).await;

    let requests = SignInRequest::query().get().await?;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].email, "sam@example.com");

    Ok(())
}

#[laravel::test]
async fn the_code_is_never_stored_in_clear(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let mail = mail::fake();

    app.post("/login").form([("email", &ann.email)]).await;

    let row = tenancy::central(async {
        db::query!("SELECT to_jsonb(r)::text FROM sign_in_requests r")
            .scalar::<String>()
            .await
    })
    .await?
    .unwrap();
    mail.assert_sent_where::<FromSite<SignInCode>>(|sent| {
        !row.contains(&format!("\"{}\"", sent.mailable().email.code)) && row.contains("$2")
    });

    Ok(())
}

#[laravel::test]
async fn the_sign_in_page_leads_back_to_a_code_that_still_works(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    app.get("/login").await.assert_inertia().equals("pending", false);

    let browser = app.post("/login").form([("email", "unknown@example.com")]).await;
    app.get("/login")
        .with_cookies_from(&browser)
        .await
        .assert_inertia()
        .equals("pending", true);

    app.travel(10.minutes());
    app.get("/login")
        .with_cookies_from(&browser)
        .await
        .assert_inertia()
        .equals("pending", false);

    Ok(())
}

#[test]
fn codes_mix_letters_and_digits_that_look_different() {
    let codes: Vec<String> = (0..200).map(|_| new_code()).collect();
    let characters: String = codes.concat();

    assert!(codes.iter().all(|code| code.len() == 6));
    assert!(characters.contains(|character: char| character.is_ascii_uppercase()));
    assert!(characters.contains(|character: char| character.is_ascii_digit()));
    assert!(!characters.contains(|character: char| character.is_ascii_lowercase() || "AEIOUYL01".contains(character)));
}
