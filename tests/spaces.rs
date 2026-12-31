use app::actions::memberships;
use app::config::tenancy::is_reserved;
use app::models::{JournalEntry, Membership, Role, Space, User};
use app::routes::web::inside_space;
use app::support::addresses::Address;
use app::support::locale::Locale;
use app::testing::{configure, create_committing, install, rebuild_database};
use laravel::db;
use laravel::model::{create, update};
use tenancy::testing::prelude::*;

/// Someone who belongs to the space.
async fn member_of(space: &Space) -> laravel::Result<User> {
    let user = User::factory().create().await?;
    memberships::add(&user, space, Role::Reader).await?;

    Ok(user)
}

#[laravel::test]
async fn an_address_opens_its_space(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille", name: "Famille" }).await?;
    create!(Space::factory() { address: "club", name: "Club" }).await?;

    app.get("/famille")
        .acting_as(&member_of(&family).await?)
        .await
        .assert_ok()
        .assert_see_html("Famille · Omnia</title>")
        .assert_inertia()
        .component("Spaces/Show")
        .equals("space.name", "Famille");

    Ok(())
}

#[laravel::test]
async fn a_space_speaks_its_own_language(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille", language: Locale::Fr }).await?;

    app.get("/famille")
        .acting_as(&member_of(&family).await?)
        .await
        .assert_see_html(r#"<html lang="fr">"#)
        .assert_inertia()
        .equals("locale", "fr")
        .equals("addresses.signOut", "/logout");

    Ok(())
}

#[laravel::test]
async fn someone_who_is_not_a_member_sees_an_unknown_address(app: Application) -> laravel::Result<()> {
    let superadmin = install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille", language: Locale::Fr }).await?;
    let club = create!(Space::factory().closed() { address: "club" }).await?;
    let stranger = member_of(&create!(Space::factory() { address: "voisins" }).await?).await?;

    for user in [&superadmin, &stranger] {
        let unknown = app.get("/inconnu").acting_as(user).await;
        unknown.assert_not_found();
        for address in [
            "/famille",
            "/club",
            "/Famille",
            &format!("/{}", family.id),
            &format!("/{}", club.id),
        ] {
            let refused = app.get(address).acting_as(user).await;
            refused.assert_not_found();
            assert_eq!(
                refused.text().replace(address.trim_start_matches('/'), "inconnu"),
                unknown.text(),
                "{address} doesn't look unknown"
            );
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_guest_signs_in_whether_the_space_exists_or_not(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    create!(Space::factory() { address: "famille" }).await?;
    create!(Space::factory().closed() { address: "club" }).await?;

    for address in ["/famille", "/club", "/inconnu"] {
        app.get(address).await.assert_redirect_to("/login");
    }

    Ok(())
}

#[laravel::test]
async fn someone_removed_loses_access_at_the_next_request(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory() { address: "famille" }).await?;
    let ann = member_of(&family).await?;
    app.get("/famille").acting_as(&ann).await.assert_ok();

    Membership::query()
        .filter(Membership::user_id.eq(ann.id))
        .delete()
        .await?;

    app.get("/famille").acting_as(&ann).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_closed_space_tells_only_its_members(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let family = create!(Space::factory().closed() { address: "famille", language: Locale::Fr }).await?;

    app.get("/famille")
        .acting_as(&member_of(&family).await?)
        .await
        .assert_ok()
        .assert_see_html("Cet espace est fermé. · Omnia</title>")
        .assert_inertia()
        .component("Spaces/Closed")
        .missing("space");

    Ok(())
}

const SAMPLE: Address = Address {
    en: "/{tenant}/settings/{section}",
    fr: "/{tenant}/reglages/{section}",
};

/// Omnia with a page of a space that has fixed words, until it has a real one.
fn with_sample_page() -> Application {
    configure()
        .with_routing(|routing, _| {
            routing.web(|route: &mut Router| {
                route.middleware(inside_space(&[&SAMPLE])).group(|route| {
                    route.get(SAMPLE.en, async || "settings");
                    route.get(SAMPLE.fr, async || "reglages");
                });
            });
        })
        .create()
}

#[laravel::test(app = with_sample_page)]
async fn the_words_of_the_other_language_redirect_to_the_same_page(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let mut family = create!(Space::factory() { address: "famille", language: Locale::Fr }).await?;
    let ann = member_of(&family).await?;

    app.get("/famille/reglages/noms").acting_as(&ann).await.assert_ok();
    app.get("/famille/settings/noms?page=2")
        .acting_as(&ann)
        .await
        .assert_redirect_to("/famille/reglages/noms?page=2");

    update!(family { language: Locale::En }).await?;

    app.get("/famille/reglages/noms?page=2")
        .acting_as(&ann)
        .await
        .assert_redirect_to("/famille/settings/noms?page=2");
    app.get("/famille/settings/noms").acting_as(&ann).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_space_keeps_its_data_when_its_address_changes() -> laravel::Result<()> {
    let app = create_committing("test_space_address");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let mut space = create!(Space::factory() { address: "famille", name: "Famille" }).await?;
        space
            .run(async { create!(JournalEntry { action: "invited" }).await })
            .await?;

        update!(space { address: "tribu" }).await?;

        let ann = member_of(&space).await?;
        app.get("/famille").acting_as(&ann).await.assert_not_found();
        app.get("/tribu")
            .acting_as(&ann)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("space.name", "Famille");
        let space = Space::find_or_fail(space.id).await?;
        assert_eq!(space.run(async { JournalEntry::query().count().await }).await?, 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_database_refuses_an_invalid_address(_app: Application) -> laravel::Result<()> {
    let too_long = "a".repeat(41);

    for address in [
        "a",
        &too_long,
        "Famille",
        "été",
        "a_b",
        "-ab",
        "ab-",
        "a b",
        "robots.txt",
    ] {
        let refused = tenancy::central(async {
            db::transaction(async |_| create!(Space::factory() { address: address }).await).await
        })
        .await;

        assert!(
            refused.is_err_and(|error| error.to_string().contains("spaces_address_check")),
            "`{address}` was accepted"
        );
    }

    create!(Space::factory() { address: "a1" }).await?;
    create!(Space::factory() { address: "a".repeat(40) }).await?;

    Ok(())
}

#[laravel::test]
async fn a_space_cannot_take_the_path_of_a_central_page(_app: Application) -> laravel::Result<()> {
    let mut space = create!(Space::factory() { address: "famille" }).await?;

    assert!(create!(Space::factory() { address: "up" }).await.is_err());
    assert!(update!(space { address: "api" }).await.is_err());
    // Even when it only starts with a path of the server...
    assert!(create!(Space::factory() { address: "upton" }).await.is_err());

    Ok(())
}

#[laravel::test]
async fn a_word_reserved_for_subdomains_is_a_valid_address(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let blog = create!(Space::factory() { address: "blog" }).await?;

    app.get("/blog").acting_as(&member_of(&blog).await?).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_paths_of_central_pages_are_reserved(app: Application) -> laravel::Result<()> {
    let list = app.command("route:list --json").await;
    let routes: Vec<serde_json::Value> = serde_json::from_str(list.output())?;
    let first_segments: Vec<_> = routes
        .iter()
        .filter_map(|route| route["uri"].as_str()?.split('/').nth(1))
        // The address of a space can't have a dot, so `robots.txt` needs no reservation...
        .filter(|segment| !segment.is_empty() && !segment.contains(['{', '_', '.']))
        .collect();
    assert!(first_segments.contains(&"api"));

    for segment in first_segments {
        assert!(
            is_reserved(segment),
            "add `{segment}` to RESERVED_ADDRESSES, or a space could take it as its address"
        );
    }

    Ok(())
}
