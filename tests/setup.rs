use app::actions::setup;
use app::models::{Installation, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, rebuild_database};
use laravel::db;
use laravel::task;
use laravel::testing::prelude::*;

fn form(token: &str) -> [(&'static str, String); 4] {
    [
        ("token", token.to_owned()),
        ("language", "fr".to_owned()),
        ("name", "Ann".to_owned()),
        ("email", " Ann@Example.com ".to_owned()),
    ]
}

#[laravel::test]
async fn every_page_leads_to_setup_until_a_superadmin_exists(app: Application) {
    for page in ["/", "/famille", "/unknown/page"] {
        app.get(page).await.assert_redirect_to("/setup");
    }

    app.get("/up").await.assert_ok();
    app.get("/setup").await.assert_ok().assert_inertia().component("Setup");
}

#[laravel::test]
async fn setup_follows_the_language_of_the_browser(app: Application) {
    app.get("/setup")
        .header("accept-language", "fr-CA")
        .await
        .assert_inertia()
        .equals("locale", "fr");
    app.get("/setup")
        .header("accept-language", "en")
        .await
        .assert_inertia()
        .equals("locale", "en");
}

#[laravel::test]
async fn setup_creates_the_superadmin_and_the_language(app: Application) -> laravel::Result<()> {
    let token = setup::token(false).await?;

    let response = app.post("/setup").form(form(&token)).await;

    let ann = User::query().first_or_fail().await?;
    assert_eq!(
        (ann.name.as_str(), ann.email.as_str(), ann.superadmin),
        ("Ann", "ann@example.com", true)
    );
    response.assert_redirect_to("/").assert_authenticated_as(&ann);
    app.get("/")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="fr">"#);

    Ok(())
}

#[laravel::test]
async fn setup_is_gone_afterwards(app: Application) -> laravel::Result<()> {
    let token = setup::token(false).await?;
    install(Locale::Fr).await?;

    app.get("/setup").await.assert_not_found();
    app.post("/setup").form(form(&token)).await.assert_not_found();
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_wrong_token_is_refused(app: Application) -> laravel::Result<()> {
    let refused = app.post("/setup").form(form("wrong")).await;
    refused.assert_invalid(&["token"]).assert_guest();

    setup::token(false).await?;
    app.post("/setup")
        .form(form("wrong"))
        .await
        .assert_invalid(&["token"])
        .assert_session_missing("_old_input.token");
    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn every_field_is_required(app: Application) {
    app.post("/setup")
        .form([("email", "ann")])
        .await
        .assert_invalid(&["token", "language", "name", "email"]);
    app.post("/setup")
        .form([("name", "Two\nlines")])
        .await
        .assert_invalid_messages(&[("name", "one line")]);
}

#[laravel::test]
async fn tries_of_the_token_are_limited(app: Application) {
    for _ in 0..5 {
        app.post("/setup").form(form("wrong")).await.assert_invalid(&["token"]);
    }

    app.post("/setup").form(form("wrong")).await.assert_status(429);
}

#[laravel::test]
async fn the_command_shows_the_same_token_until_it_is_replaced(app: Application) -> laravel::Result<()> {
    let first = app.command("setup:token").await.output().trim().to_owned();
    assert!(first.len() >= 40);
    app.command("setup:token").await.assert_output_contains(&first);

    let second = app.command("setup:token --replace").await.output().trim().to_owned();
    assert_ne!(first, second);

    app.post("/setup").form(form(&first)).await.assert_invalid(&["token"]);
    app.post("/setup").form(form(&second)).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn the_command_says_when_setup_is_done(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.command("setup:token")
        .await
        .assert_failed()
        .assert_error_output_contains("already set up");

    Ok(())
}

#[laravel::test]
async fn two_simultaneous_setups_create_one_superadmin() -> laravel::Result<()> {
    let app = create_committing("test_setup");

    app.scope(async || {
        rebuild_database(&app).await;
        let token = setup::token(false).await?;

        let (ann, sam) = task::try_join!(
            setup::install(&token, Locale::Fr, "Ann", "ann@example.com"),
            setup::install(&token, Locale::En, "Sam", "sam@example.com"),
        )?;

        assert!(ann.is_some() != sam.is_some());
        assert_eq!(User::query().count().await?, 1);
        assert!(Installation::current().await?.setup_token.is_none());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_token_is_never_stored_in_clear(_app: Application) -> laravel::Result<()> {
    let token = setup::token(false).await?;

    let stored = tenancy::central(async {
        db::query!("SELECT setup_token FROM installations")
            .scalar::<String>()
            .await
    })
    .await?;
    assert!(!stored.unwrap().contains(&token));
    assert!(!format!("{:?}", Installation::current().await?).contains(&token));

    Ok(())
}

#[laravel::test]
async fn a_token_that_can_no_longer_be_read_can_be_replaced(app: Application) -> laravel::Result<()> {
    // As after a change of `APP_KEY`...
    tenancy::central(async {
        db::query!("UPDATE installations SET setup_token = 'unreadable'")
            .update()
            .await
    })
    .await?;
    app.command("setup:token").await.assert_failed();

    let token = app.command("setup:token --replace").await.output().trim().to_owned();

    app.post("/setup").form(form(&token)).await.assert_redirect_to("/");

    Ok(())
}
