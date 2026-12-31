use app::support::locale::Locale;
use app::testing::install;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="en">"#)
        .assert_see_html("Omnia – Manage your collection of everything</title>")
        .assert_inertia()
        .component("Welcome")
        .equals("locale", "en");

    Ok(())
}

#[laravel::test]
async fn a_page_declares_the_language_of_the_main_site(app: Application) -> laravel::Result<()> {
    install(Locale::Fr).await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_see_html("Omnia – Toutes tes collections, au même endroit</title>")
        .assert_inertia()
        .equals("locale", "fr");

    Ok(())
}
