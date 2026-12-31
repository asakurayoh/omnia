use app::support::locale::Locale;
use app::testing::install;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_greets_the_person(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.get("/")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="en">"#)
        .assert_see_html("Home page · Omnia</title>")
        .assert_inertia()
        .component("Home")
        .equals("locale", "en")
        .equals("user", json!({ "name": ann.name, "superadmin": true }));

    Ok(())
}

#[laravel::test]
async fn a_page_declares_the_language_of_the_main_site(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::Fr).await?;

    app.get("/")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_see_html("Accueil · Omnia</title>")
        .assert_inertia()
        .equals("locale", "fr");

    Ok(())
}

#[laravel::test]
async fn a_guest_must_sign_in(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    app.get("/").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_browser_keeps_no_readable_copy_of_a_page(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.get("/")
        .acting_as(&ann)
        .await
        .assert_header("cache-control", "no-store")
        .assert_see_html(r#""encryptHistory":true"#);

    Ok(())
}
