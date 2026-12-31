use app::mail::{FromSite, SignInCode};
use app::support::locale::Locale;
use app::testing::install;
use app::{actions::sign_in, models::Installation};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_language_changes_the_main_site_and_the_answer(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.get("/admin/settings")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Installation")
        .equals("name", "Omnia")
        .equals("language", "en");
    let saved = app
        .put("/admin/settings")
        .acting_as(&ann)
        .form([("name", "Omnia"), ("language", "fr")])
        .await;
    saved.assert_redirect_to("/admin/reglages");
    app.get("/admin/reglages")
        .with_cookies_from(&saved)
        .acting_as(&ann)
        .await
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_inertia()
        .flash("toast", "Les réglages ont été enregistrés.");

    Ok(())
}

#[laravel::test]
async fn the_name_appears_in_the_tabs_and_as_the_sender(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;
    let emails = mail::fake();

    app.put("/admin/settings")
        .acting_as(&ann)
        .form([("name", "Chez <Ann>"), ("language", "en")])
        .await
        .assert_redirect_to("/admin/settings");

    app.get("/")
        .acting_as(&ann)
        .await
        .assert_see_html("Home page · Chez &lt;Ann&gt;</title>")
        .assert_inertia()
        .equals("siteName", "Chez <Ann>");
    sign_in::request(&ann.email, "192.0.2.1", false).await?.unwrap();
    emails.assert_sent::<FromSite<SignInCode>>();
    let email = mail::render(FromSite::new(
        SignInCode::new("K7MXR4"),
        &Installation::current().await?,
    ))?;
    assert_eq!(email.from().name(), Some("Chez <Ann>"));

    Ok(())
}

#[laravel::test]
async fn both_settings_are_required(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.put("/admin/settings")
        .acting_as(&ann)
        .form([("name", " "), ("language", "de")])
        .await
        .assert_invalid(&["name", "language"]);
    for name in ["Chez\nAnn", "Chez\u{85}Ann"] {
        app.put("/admin/settings")
            .acting_as(&ann)
            .form([("name", name), ("language", "en")])
            .await
            .assert_invalid(&["name"]);
    }
    assert_eq!(Installation::current().await?.name, "Omnia");

    Ok(())
}

#[laravel::test]
async fn any_name_keeps_the_site_working(app: Application) -> laravel::Result<()> {
    let ann = install(Locale::En).await?;

    app.put("/admin/settings")
        .acting_as(&ann)
        .form([("name", "100 %s"), ("language", "en")])
        .await
        .assert_redirect_to("/admin/settings");

    app.get("/admin/settings")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("name", "100 %s");

    Ok(())
}
