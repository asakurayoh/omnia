use laravel::testing::prelude::*;

fn local() -> Application {
    app::testing::configure_without_database()
        .with_env("APP_ENV", "local")
        .create()
}

#[laravel::test(app = local)]
async fn the_address_chooses_the_language_and_the_page(app: Application) {
    app.get("/_dev/interface?locale=fr&page=members")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_inertia()
        .component("Dev/Interface")
        .equals("locale", "fr")
        .equals("page", "members");
}

#[laravel::test(app = local)]
async fn an_unknown_choice_falls_back_to_the_default(app: Application) {
    app.get("/_dev/interface?locale=es&page=nothing")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="en">"#)
        .assert_inertia()
        .equals("locale", "en")
        .equals("page", "components");
}

#[laravel::test]
async fn the_page_does_not_exist_outside_local(app: Application) {
    app.get("/_dev/interface").await.assert_not_found();
}
