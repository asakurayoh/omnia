//! The language that the first manager chooses, and the settings of a space.

use app::actions::memberships;
use app::models::{Role, Space, User};
use app::support::locale::Locale;
use app::testing::{create_committing, install, journal, rebuild_database, routes};
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Someone with this role in the space.
async fn person(space: &Space, role: Role) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    memberships::add(&user, space, role).await?;

    Ok(user)
}

#[laravel::test]
async fn only_managers_open_the_settings_and_the_journal(app: Application) -> laravel::Result<()> {
    let superadmin = install(Locale::En).await?;
    let family = create!(Space::factory() { address: "family", language: Locale::En }).await?;
    let manager = person(&family, Role::Manager).await?;
    let others = [
        person(&family, Role::Member).await?,
        person(&family, Role::Reader).await?,
    ];
    let pages: Vec<_> = routes(&app)
        .await?
        .into_iter()
        .filter(|(_, uri)| {
            ["language", "langue", "settings", "reglages", "journal"]
                .iter()
                .any(|page| *uri == format!("/{{tenant}}/{page}"))
        })
        .map(|(method, uri)| (method, uri.replace("{tenant}", "family")))
        .collect();
    assert_eq!(pages.len(), 9, "{pages:?}");

    for (method, path) in pages {
        let send = async |user: &User| app.request(method.clone(), &path).acting_as(user).await;
        for user in &others {
            if method == Method::GET && ["/family/langue", "/family/reglages"].contains(&path.as_str()) {
                send(user).await.assert_redirect();
            } else {
                send(user).await.assert_forbidden();
            }
        }
        send(&superadmin).await.assert_not_found();
    }

    let links = |links: Value| json!({ "settings": links["settings"], "journal": links["journal"] });
    app.get("/family")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .satisfies("currentSpace.links", |shown: Value| {
            links(shown) == json!({ "settings": "/family/settings", "journal": "/family/journal" })
        });
    for user in &others {
        app.get("/family")
            .acting_as(user)
            .await
            .assert_ok()
            .assert_inertia()
            .satisfies("currentSpace.links", |shown: Value| {
                links(shown) == json!({ "settings": null, "journal": null })
            });
    }

    Ok(())
}

#[laravel::test]
async fn the_first_manager_chooses_the_language_once() -> laravel::Result<()> {
    let app = create_committing("test_space_language");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let family = create!(Space::factory().unconfirmed() { address: "famille" }).await?;
        let sam = person(&family, Role::Manager).await?;
        let kim = person(&family, Role::Manager).await?;
        let choose = async |user: &User, language: &str| {
            app.put("/famille/langue")
                .acting_as(user)
                .form([("language", language)])
                .await
        };

        for role in [Role::Member, Role::Reader] {
            app.get("/famille")
                .acting_as(&person(&family, role).await?)
                .await
                .assert_ok()
                .assert_inertia()
                .component("Spaces/Show");
        }
        app.get("/famille")
            .acting_as(&sam)
            .await
            .assert_redirect_to("/famille/langue");
        app.get("/famille/langue")
            .acting_as(&sam)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Spaces/Language")
            .equals("language", "fr")
            .equals("action", "/famille/langue");
        choose(&sam, "de").await.assert_invalid(&["language"]);

        choose(&sam, "en").await.assert_redirect_to("/famille");
        // The page of another manager was already open...
        let late = choose(&kim, "fr").await;
        late.assert_redirect_to("/famille");
        app.get("/famille")
            .acting_as(&kim)
            .with_cookies_from(&late)
            .await
            .assert_inertia()
            .flash(
                "toast",
                "Another manager already chose the language. You can change it in the settings.",
            );

        assert_eq!(Space::find_or_fail(family.id).await?.language, Locale::En);
        for user in [&sam, &kim] {
            app.get("/famille").acting_as(user).await.assert_ok();
            app.get("/famille/language")
                .acting_as(user)
                .await
                .assert_redirect_to("/famille");
        }
        assert_eq!(
            journal(&family).await?,
            [(
                Some(sam.name),
                "space.changed".to_owned(),
                json!({ "language": { "from": "fr", "to": "en" } })
            )]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_manager_who_keeps_the_language_is_not_asked_again(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory().unconfirmed() { address: "famille" }).await?;
    let sam = person(&family, Role::Manager).await?;

    app.put("/famille/langue")
        .acting_as(&sam)
        .form([("language", "fr")])
        .await
        .assert_redirect_to("/famille");

    app.get("/famille").acting_as(&sam).await.assert_ok();
    assert!(journal(&family).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_manager_changes_the_name_and_the_language_but_not_the_address() -> laravel::Result<()> {
    let app = create_committing("test_space_settings");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let family = create!(Space::factory().unconfirmed() { name: "Famille", address: "famille" }).await?;
        let sam = person(&family, Role::Manager).await?;
        app.get("/famille/reglages")
            .acting_as(&sam)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Spaces/Settings")
            .equals("name", "Famille")
            .equals("address", "/famille")
            .equals("language", "fr");

        let saved = app
            .put("/famille/reglages")
            .acting_as(&sam)
            .form([("name", "Family"), ("language", "en"), ("address", "tribe")])
            .await;

        // The page opens again at its address in the new language...
        saved.assert_redirect_to("/famille/settings");
        app.get("/famille/settings")
            .acting_as(&sam)
            .with_cookies_from(&saved)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("locale", "en")
            .flash("toast", "The settings were saved.");
        let space = Space::find_or_fail(family.id).await?;
        assert_eq!(
            (space.name.as_str(), space.address.as_str(), space.language),
            ("Family", "famille", Locale::En)
        );
        assert!(space.language_confirmed);
        assert_eq!(
            journal(&family).await?,
            [(
                Some(sam.name),
                "space.changed".to_owned(),
                json!({
                    "name": { "from": "Famille", "to": "Family" },
                    "language": { "from": "fr", "to": "en" },
                })
            )]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn invalid_settings_are_refused(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { name: "Famille", address: "famille" }).await?;
    let sam = person(&family, Role::Manager).await?;
    let too_long = "a".repeat(256);

    for name in ["", " ", "Two\nlines", &too_long] {
        app.put("/famille/reglages")
            .acting_as(&sam)
            .form([("name", name), ("language", "de")])
            .await
            .assert_invalid(&["name", "language"]);
    }
    assert_eq!(Space::find_or_fail(family.id).await?.name, "Famille");

    Ok(())
}
