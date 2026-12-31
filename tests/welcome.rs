use laravel::testing::prelude::*;

fn french() -> Application {
    app::testing::configure_without_database()
        .with_env("APP_LOCALE", "fr")
        .create()
}

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="en">"#)
        .assert_see_html("Omnia – Manage your collection of everything</title>")
        .assert_inertia()
        .component("Welcome")
        .equals("locale", "en");
}

#[laravel::test(app = french)]
async fn a_page_declares_the_language_of_the_server(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_see_html("Omnia – Toutes tes collections, au même endroit</title>")
        .assert_inertia()
        .equals("locale", "fr");
}

fn canadian_french() -> Application {
    app::testing::configure_without_database()
        .with_env("APP_LOCALE", "fr_CA")
        .create()
}

#[laravel::test(app = canadian_french)]
async fn a_regional_language_uses_its_translation(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_inertia()
        .equals("locale", "fr");
}
