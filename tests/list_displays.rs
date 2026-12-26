//! Whether each user sees their items as cards or as a grid, on each list.

use app::models::{EntityType, ItemType, ListPreference, User};
use app::testing::activities;
use laravel::Application;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn choose(app: &Application, user: &User, display: Value) -> TestResponse {
    app.put("/list-display").acting_as(user).json(display).await
}

/// What the page at `path` shows, with what it's sorted by.
async fn shown(app: &Application, user: &User, path: &str) -> (Value, Value) {
    let response = app.get(path).acting_as(user).await;
    let page = response.assert_ok().assert_inertia();

    (
        page.prop("display").expect("a display").clone(),
        page.prop("sort").expect("an order")["by"].clone(),
    )
}

#[laravel::test]
async fn a_display_is_remembered_for_its_user_and_its_list_alone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let books = create!(ItemType::factory() { slug: "books" }).await?;
    create!(ItemType::factory() { slug: "films" }).await?;
    let logged = activities().await?.len();
    let (list, grid) = (json!("list"), json!("grid"));

    assert_eq!(shown(&app, &user, "/").await, (list.clone(), json!("created")));

    choose(&app, &user, json!({ "display": "grid" }))
        .await
        .assert_no_content();
    for display in ["list", "grid"] {
        choose(&app, &user, json!({ "item_type_id": books.id, "display": display }))
            .await
            .assert_no_content();
    }

    for (user, path, expected) in [
        (&user, "/", &grid),
        (&user, "/collection/books", &grid),
        (&user, "/collection/films", &list),
        (&other, "/", &list),
        (&other, "/collection/books", &list),
    ] {
        assert_eq!(
            shown(&app, user, path).await,
            (expected.clone(), json!("created")),
            "{path}"
        );
    }
    assert_eq!(ListPreference::query().count().await?, 2);
    assert_eq!(activities().await?.len(), logged);

    Ok(())
}

#[laravel::test]
async fn the_display_and_the_order_of_a_list_leave_each_other(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let sort = async |by: &str| {
        app.put("/sort-order")
            .acting_as(&user)
            .json(json!({ "sort": by, "direction": "asc" }))
            .await
            .assert_no_content();
    };

    choose(&app, &user, json!({ "display": "grid" }))
        .await
        .assert_no_content();
    sort("title").await;
    assert_eq!(shown(&app, &user, "/").await, (json!("grid"), json!("title")));

    choose(&app, &user, json!({ "display": "list" }))
        .await
        .assert_no_content();
    assert_eq!(shown(&app, &user, "/").await, (json!("list"), json!("title")));
    assert_eq!(ListPreference::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn only_a_display_that_a_list_of_items_has_is_saved(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;

    app.put("/list-display")
        .json(json!({ "display": "grid" }))
        .await
        .assert_unauthorized();
    for display in [
        json!({}),
        json!({ "display": "table" }),
        json!({ "display": Value::Null }),
    ] {
        choose(&app, &user, display).await.assert_invalid(&["display"]);
    }
    choose(&app, &user, json!({ "item_type_id": "books", "display": "grid" }))
        .await
        .assert_invalid(&["item_type_id"]);
    // Entities have no grid.
    choose(&app, &user, json!({ "item_type_id": authors.id, "display": "grid" }))
        .await
        .assert_not_found();
    assert_eq!(ListPreference::query().count().await?, 0);

    Ok(())
}
