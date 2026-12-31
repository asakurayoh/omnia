use app::models::{JournalEntry, Space};
use app::support::locale::Locale;
use app::testing::{create_committing, install, rebuild_database};
use laravel::db;
use laravel::model::{create, update};
use tenancy::testing::prelude::*;

#[laravel::test]
async fn an_address_opens_its_space(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    create!(Space::factory() { address: "famille", name: "Famille" }).await?;
    create!(Space::factory() { address: "club", name: "Club" }).await?;

    app.get("/famille")
        .await
        .assert_ok()
        .assert_see_html("Famille · Omnia</title>")
        .assert_inertia()
        .component("Spaces/Show")
        .equals("space.name", "Famille");

    Ok(())
}

#[laravel::test]
async fn an_unknown_address_is_not_found(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    let space = create!(Space::factory() { address: "famille" }).await?;

    app.get("/inconnu").await.assert_not_found();
    app.get("/Famille").await.assert_not_found();
    app.get(format!("/{}", space.id)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_closed_space_is_not_found(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    create!(Space::factory().closed() { address: "famille" }).await?;

    app.get("/famille").await.assert_not_found();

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

        app.get("/famille").await.assert_not_found();
        app.get("/tribu")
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

    Ok(())
}

#[laravel::test]
async fn a_word_reserved_for_subdomains_is_a_valid_address(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    create!(Space::factory() { address: "blog" }).await?;

    app.get("/blog").await.assert_ok();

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
            tenancy::is_reserved(segment),
            "add `{segment}` to RESERVED_ADDRESSES, or a space could take it as its address"
        );
    }

    Ok(())
}
