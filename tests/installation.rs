//! What lets a browser install Omnia, and the page it shows without a connection.

use app::models::{Locale, Setting};
use laravel::model::update;
use laravel::testing::prelude::*;

async fn speak_french() -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    Ok(())
}

/// These answer anyone, even before setup, and start no session.
#[laravel::test]
async fn a_browser_reads_them_without_signing_in_nor_setup(app: Application) {
    for path in ["/manifest.webmanifest", "/sw.js", "/offline"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_header("Cache-Control", "no-cache")
            .assert_header_missing("Set-Cookie");
    }
}

#[laravel::test]
async fn the_manifest_describes_the_installed_application(app: Application) -> laravel::Result<()> {
    speak_french().await?;

    app.get("/manifest.webmanifest")
        .await
        .assert_header("Content-Type", "application/manifest+json")
        .assert_json_path("name", "Omnia")
        .assert_json_path("lang", "fr")
        .assert_json_path("id", "/")
        .assert_json_path("start_url", "/")
        .assert_json_path("scope", "/")
        .assert_json_path("display", "standalone");

    Ok(())
}

#[laravel::test]
async fn the_page_without_a_connection_is_in_the_application_language(app: Application) -> laravel::Result<()> {
    app.get("/offline")
        .await
        .assert_see_text("No connection")
        .assert_see_text("Try again");

    speak_french().await?;

    app.get("/offline")
        .await
        .assert_see_text("Pas de connexion")
        .assert_see_text("Réessayer");

    Ok(())
}

#[laravel::test]
async fn the_page_without_a_connection_loads_nothing_else(app: Application) {
    app.get("/offline")
        .await
        .assert_dont_see_html("<script")
        .assert_dont_see_html("<link")
        .assert_dont_see_html("src=")
        .assert_dont_see_html("url(");
}

#[laravel::test]
async fn the_service_worker_changes_with_the_language(app: Application) -> laravel::Result<()> {
    let english = app.get("/sw.js").await;
    english.assert_header("Content-Type", "text/javascript; charset=utf-8");
    let again = app.get("/sw.js").await;
    assert_eq!(english.text(), again.text());

    speak_french().await?;

    assert_ne!(english.text(), app.get("/sw.js").await.text());

    Ok(())
}
