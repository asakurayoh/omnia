use app::testing::create_local;
use laravel::testing::prelude::*;

#[laravel::test(app = create_local)]
async fn the_address_chooses_the_language_and_the_page(app: Application) {
    app.get("/_dev/interface/members?locale=fr")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_see_html("Membres · Omnia</title>")
        .assert_inertia()
        .component("Dev/Interface")
        .equals("locale", "fr")
        .equals("page", "members");
}

#[laravel::test(app = create_local)]
async fn an_unknown_language_falls_back_to_the_default(app: Application) {
    app.get("/_dev/interface?locale=es")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="en">"#)
        .assert_inertia()
        .equals("locale", "en")
        .equals("page", "components");
}

#[laravel::test(app = create_local)]
async fn an_unknown_page_does_not_exist(app: Application) {
    app.get("/_dev/interface/nothing").await.assert_not_found();
}

#[laravel::test]
async fn the_page_does_not_exist_outside_local(app: Application) {
    app.get("/_dev/interface").await.assert_not_found();
}
