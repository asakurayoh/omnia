use std::collections::BTreeSet;

use app::actions::diagnostics::{self, Check, Problem, State};
use app::models::{Setting, User};
use app::testing::{
    committing, configure, database_with_wrong, lose_app_key, on_server, unreachable_database, with_google,
};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const PAGE: &str = "/setup/diagnostics";
const BROKEN_APP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/broken-app");
const PUBLIC_ADDRESS: &str = "https://omnia.example.com";

/// Open `path` as a browser does.
async fn open(app: &Application, path: &str) -> TestResponse {
    app.get(path)
        .header("Accept", "text/html,application/xhtml+xml,*/*;q=0.8")
        .await
}

async fn state(check: Check) -> State {
    diagnostics::run(diagnostics::database().await, PUBLIC_ADDRESS)
        .await
        .state(check)
}

#[laravel::test]
async fn setup_shows_at_once_when_everything_is_correct(app: Application) {
    open(&app, "/").await.assert_redirect_to("/setup");
    open(&app, "/setup").await.assert_inertia().component("Setup/Create");
}

#[laravel::test]
async fn the_page_shows_on_request_when_everything_is_correct(app: Application) {
    open(&app, PAGE)
        .await
        .assert_ok()
        .assert_see_text("Omnia is ready")
        .assert_see_text("Continue to setup")
        .assert_dont_see_html("class=\"problem\"")
        .assert_dont_see_html("<script");
}

#[laravel::test]
async fn without_an_encryption_key_every_page_shows_the_diagnostics() {
    let app = configure().with_env("APP_KEY", "").create();

    open(&app, "/")
        .await
        .assert_status(503)
        .assert_see_text("There is no encryption key.")
        .assert_see_text("./omnia key:generate --show")
        .assert_see_text("1 problem to fix before setup.")
        .assert_see_text("Check again");
    open(&app, "/setup")
        .await
        .assert_status(302)
        .assert_header("Location", PAGE);
}

#[laravel::test]
async fn an_encryption_key_of_the_wrong_length_is_a_problem() {
    let app = configure().with_env("APP_KEY", "base64:c2hvcnQ=").create();

    open(&app, "/")
        .await
        .assert_status(503)
        .assert_see_text("The encryption key isn’t complete")
        .assert_dont_see("c2hvcnQ");
}

#[laravel::test]
async fn an_invalid_previous_key_is_a_problem() {
    let app = configure().with_env("APP_PREVIOUS_KEYS", "base64:c2hvcnQ=").create();

    open(&app, PAGE).await.assert_see_text("APP_PREVIOUS_KEYS");
}

#[laravel::test]
async fn without_its_database_everyone_sees_the_page_and_no_secret() {
    let app = unreachable_database();

    for path in ["/", PAGE] {
        open(&app, path)
            .await
            .assert_see_text("Omnia can’t reach the database server.")
            .assert_see_text("Not checked: it needs the database.")
            .assert_see_text("Not checked: it needs the database tables.")
            .assert_see_text("1 problem to fix.")
            .assert_dont_see("hidden-user")
            .assert_dont_see("hidden-password")
            .assert_dont_see("hidden-database")
            .assert_dont_see("127.0.0.1:1");
    }
    open(&app, "/").await.assert_status(503);
    open(&app, "/setup")
        .await
        .assert_status(302)
        .assert_header("Location", PAGE);
}

#[laravel::test]
async fn inertia_visits_load_the_page_in_full() {
    let app = unreachable_database();

    app.get("/")
        .header("Accept", "text/html, application/xhtml+xml")
        .header("X-Inertia", "true")
        .await
        .assert_status(409)
        .assert_header("X-Inertia-Location", PAGE);
}

#[laravel::test]
async fn what_a_page_loads_keeps_its_own_error() {
    let app = unreachable_database();

    app.get("/")
        .header("Accept", "application/json")
        .await
        .assert_status(500);
}

#[laravel::test]
async fn a_missing_migration_is_a_problem(app: Application) -> laravel::Result<()> {
    db::table("migrations")
        .filter(db::col("migration").eq("2026_12_24_000000_index_lists_and_searches"))
        .delete()
        .await?;

    open(&app, "/setup").await.assert_header("Location", PAGE);
    open(&app, PAGE)
        .await
        .assert_see_text("The tables aren’t up to date.")
        .assert_see_text("sudo -u omnia ./omnia migrate --force")
        .assert_see_text("Not checked: it needs the database tables.");

    Ok(())
}

#[laravel::test]
async fn without_tables_every_page_shows_the_diagnostics(app: Application) -> laravel::Result<()> {
    db::query!("DROP SCHEMA public CASCADE").statement().await?;
    db::query!("CREATE SCHEMA public").statement().await?;

    open(&app, "/")
        .await
        .assert_status(503)
        .assert_see_text("The tables aren’t created yet.");

    Ok(())
}

/// The packages' migrations are listed by hand, so a new one must fail here.
#[laravel::test]
async fn the_checked_migrations_are_those_of_the_database(_app: Application) -> laravel::Result<()> {
    let ran: BTreeSet<String> = db::table("migrations").pluck("migration").await?.into_iter().collect();
    let checked: BTreeSet<String> = diagnostics::migrations().map(str::to_owned).collect();

    assert_eq!(checked, ran);

    Ok(())
}

#[laravel::test]
async fn secrets_that_no_key_decrypts_are_a_problem(app: Application) -> laravel::Result<()> {
    Setting::regenerate_setup_token().await?;
    with_google(None).await?;
    assert_eq!(state(Check::Secrets).await, State::Correct);

    lose_app_key().await?;

    open(&app, "/setup").await.assert_header("Location", PAGE);
    open(&app, PAGE)
        .await
        .assert_see_text("setup:token --regenerate")
        .assert_see_text("google:disable --force");

    Ok(())
}

#[laravel::test]
async fn a_missing_interface_and_a_closed_storage_show_together() {
    let app = configure().with_env("APP_BASE_PATH", BROKEN_APP).create();

    open(&app, "/setup").await.assert_header("Location", PAGE);
    open(&app, PAGE)
        .await
        .assert_ok()
        .assert_see_text("2 problems to fix before setup.")
        .assert_see_text("npm ci && npm run build")
        .assert_see_text("sudo chown -R omnia: /opt/omnia/storage");
}

#[laravel::test]
async fn after_setup_only_administrators_open_the_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    open(&app, PAGE).await.assert_redirect_to("/login");
    app.get(PAGE)
        .acting_as(&member)
        .header("Accept", "text/html")
        .await
        .assert_forbidden();
    app.get(PAGE)
        .acting_as(&admin)
        .header("Accept", "text/html")
        .await
        .assert_ok()
        .assert_see_text("Back to Omnia");

    Ok(())
}

#[laravel::test]
async fn after_setup_an_error_stays_an_error(app: Application) -> laravel::Result<()> {
    with_google(None).await?;
    User::factory().admin().create().await?;
    lose_app_key().await?;

    open(&app, "/login")
        .await
        .assert_status(500)
        .assert_dont_see("Saved secrets");

    Ok(())
}

#[laravel::test]
async fn the_page_speaks_the_language_of_the_browser_or_the_chosen_one(app: Application) {
    app.get(PAGE)
        .header("Accept", "text/html")
        .header("Accept-Language", "fr-CA,fr;q=0.9,en;q=0.8")
        .await
        .assert_see_text("Omnia est prêt")
        .assert_see_html("<html lang=\"fr\">");
    app.get(format!("{PAGE}?lang=en"))
        .header("Accept", "text/html")
        .header("Accept-Language", "fr-CA")
        .await
        .assert_see_text("Omnia is ready");
}

#[laravel::test]
async fn checking_again_keeps_the_chosen_language() {
    let app = configure().with_env("APP_KEY", "").create();

    open(&app, &format!("{PAGE}?lang=fr"))
        .await
        .assert_see_html("href=\"&#x2f;setup?lang=fr\"");
    open(&app, "/setup?lang=fr")
        .await
        .assert_header("Location", "/setup/diagnostics?lang=fr");
}

#[laravel::test]
async fn screen_readers_hear_the_state_of_each_check() {
    let app = unreachable_database();

    open(&app, PAGE)
        .await
        .assert_see_html("Database<span class=\"sr-only\"> – Problem</span>")
        .assert_see_html("Encryption key<span class=\"sr-only\"> – Correct</span>")
        .assert_see_html("Database tables<span class=\"sr-only\"> – Not checked</span>");
}

/// Each of these addresses fails in its own way on the real server of the tests.
#[laravel::test]
async fn each_failure_of_the_database_has_its_own_message() {
    for (change, problem) in [
        ("password", Problem::DatabaseRefused),
        ("database", Problem::DatabaseMissing),
        ("port", Problem::DatabaseUnreachable),
    ] {
        let app = database_with_wrong(change);

        assert_eq!(
            app.scope(diagnostics::database).await,
            State::Problem(problem),
            "{change}"
        );
    }
}

/// The checks that only matter in production, whose applications can't refresh the database: they share one, migrated
/// here once.
#[laravel::test]
async fn a_server_has_more_to_check() -> laravel::Result<()> {
    let database = committing("diagnostics");
    database.command("migrate:fresh --force").await.assert_successful();

    let server = |vars: &[(&str, &str)]| on_server("diagnostics", PUBLIC_ADDRESS, vars);
    let setup = format!("{PUBLIC_ADDRESS}/setup");
    let page = format!("{PUBLIC_ADDRESS}{PAGE}");

    open(&server(&[]), &setup)
        .await
        .assert_inertia()
        .component("Setup/Create");

    let volatile = server(&[("SESSION_DRIVER", "cookie"), ("CACHE_STORE", "memory")]);
    open(&volatile, &setup).await.assert_header("Location", PAGE);
    open(&volatile, &page)
        .await
        .assert_see_text("SESSION_DRIVER=database CACHE_STORE=database");

    // TrustHosts refuses this address: the page must say so, not a bare 400.
    for path in ["/", "/setup/diagnostics"] {
        open(&server(&[]), &format!("https://other.example.org{path}"))
            .await
            .assert_see_text("This page’s address isn’t the one in Omnia’s settings.")
            .assert_header("X-Content-Type-Options", "nosniff")
            .assert_dont_see("omnia.example.com");
    }

    open(&server(&[]), &format!("http://omnia.example.com{PAGE}"))
        .await
        .assert_see_text("TRUSTED_PROXIES=127.0.0.1");

    let silent = server(&[("MAIL_MAILER", "log")]);
    open(&silent, &page)
        .await
        .assert_see_text("Nobody could sign in")
        .assert_see_text("sudo -u omnia ./omnia google:configure");
    silent.scope(async || with_google(None).await).await?;
    open(&silent, &page).await.assert_see_text("Omnia is ready");

    Ok(())
}
