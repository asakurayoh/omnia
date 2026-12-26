use app::models::{
    Entity, EntityType, Item, ItemType, ItemTypeProperty, LinkValue, PropertyKind, PropertyValues, User,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

async fn item_type(plural: &str, position: i32) -> laravel::Result<ItemType> {
    create!(ItemType::factory() { plural, slug: plural.to_lowercase(), position }).await
}

async fn property(
    item_type: &ItemType,
    label: &str,
    kind: PropertyKind,
    position: i32,
) -> laravel::Result<ItemTypeProperty> {
    create!(item_type.properties() { label, slug: label.to_lowercase(), kind, required: false, position }).await
}

/// A property that links to authors, and `count` of them, from Author 00.
async fn authors(item_type: &ItemType, count: usize) -> laravel::Result<(ItemTypeProperty, Vec<Entity>)> {
    let entity_type = create!(EntityType::factory() { singular: "Author", slug: "authors" }).await?;
    let property = create!(item_type.properties() {
        label: "Author",
        slug: "author",
        kind: PropertyKind::Entity,
        entity_type_id: entity_type.id,
        multiple: true,
        required: false,
        position: 0,
    })
    .await?;
    let mut authors = Vec::new();
    for number in 0..count {
        let title = format!("Author {number:02}");
        let sort_title = title.clone();
        authors.push(create!(Entity::factory() { entity_type_id: entity_type.id, title, sort_title }).await?);
    }

    Ok((property, authors))
}

async fn item(user: &User, item_type: &ItemType, values: Value) -> laravel::Result<Item> {
    create!(Item::factory() {
        user_id: user.id,
        item_type_id: item_type.id,
        values: serde_json::from_value::<PropertyValues>(values)?,
    })
    .await
}

async fn item_added(user: &User, item_type: &ItemType, at: &str) -> laravel::Result<()> {
    let mut item = item(user, item_type, json!({})).await?;
    let created_at: Timestamp = at.parse().expect("a time");
    update!(item { created_at }).await
}

fn on(app: &Application, time: &str) {
    app.travel_to(time.parse::<Timestamp>().expect("a time"));
}

/// The columns that have items, as their first month or year and their number.
fn filled(columns: &[Value]) -> Vec<(String, u64)> {
    columns
        .iter()
        .filter_map(|column| {
            let count = column["count"].as_u64().filter(|count| *count > 0)?;
            Some((column["from"].as_str()?.to_owned(), count))
        })
        .collect()
}

#[laravel::test]
async fn only_signed_in_users_have_statistics(app: Application) {
    User::factory().create().await.unwrap();

    app.get("/statistics").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn each_property_that_suits_a_chart_has_one_in_the_order_of_the_type(app: Application) -> laravel::Result<()> {
    let (user, other) = (User::factory().create().await?, User::factory().create().await?);
    let books = item_type("Books", 0).await?;
    let (author, authors) = authors(&books, 1).await?;
    let year = property(&books, "Year", PropertyKind::Number, 1).await?;
    let title = property(&books, "Title", PropertyKind::Text, 2).await?;
    let read = property(&books, "Read", PropertyKind::Boolean, 3).await?;
    // No item of the user has a value for these.
    let pages = property(&books, "Pages", PropertyKind::Number, 4).await?;
    let lent = property(&books, "Lent", PropertyKind::Boolean, 5).await?;
    let [author, year, title, read, pages, lent] =
        [author, year, title, read, pages, lent].map(|property| property.id.to_string());
    let id = authors[0].id.to_string();
    item(
        &user,
        &books,
        json!({ &author: [id], &year: 1965, &title: "Dune", &read: true }),
    )
    .await?;
    item(&user, &books, json!({ &author: [id], &year: 1984, &read: false })).await?;
    item(&user, &books, json!({ &year: 1969, &read: true })).await?;
    item(&user, &books, json!({ &title: "Not read, nor dated" })).await?;
    item(
        &other,
        &books,
        json!({ &author: [id], &year: 2020, &read: true, &pages: 100, &lent: true }),
    )
    .await?;

    app.get("/statistics/books")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Statistics")
        .equals("itemTypeId", books.id.to_string())
        .has_count("charts", 3)
        .equals("charts.0.label", "Author")
        .equals("charts.0.kind", "entity")
        .equals(
            "charts.0.entities",
            json!([{ "id": id, "title": "Author 00", "count": 2 }]),
        )
        .equals("charts.0.has_more", false)
        .equals("charts.1.kind", "number")
        .equals(
            "charts.1.ranges",
            json!([
                { "from": "1965", "to": "1969", "count": 2 },
                { "from": "1970", "to": "1974", "count": 0 },
                { "from": "1975", "to": "1979", "count": 0 },
                { "from": "1980", "to": "1984", "count": 1 },
            ]),
        )
        .equals("charts.2.kind", "boolean")
        .equals("charts.2.yes", 2)
        .equals("charts.2.no", 1)
        .equals("charts.2.not_set", 1);

    app.get("/statistics")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("itemTypeId", Value::Null)
        .has_count("charts", 0);

    Ok(())
}

#[laravel::test]
async fn dates_count_by_year_whatever_their_precision(app: Application) -> laravel::Result<()> {
    let (user, other) = (User::factory().create().await?, User::factory().create().await?);
    let books = item_type("Books", 0).await?;
    let bought = property(&books, "Bought", PropertyKind::Date, 0).await?.id.to_string();
    // No item of the user has a value for it.
    property(&books, "Lent", PropertyKind::Date, 1).await?;
    for date in ["1965", "1965-08", "1967-12-31", "1968-01-01"] {
        item(&user, &books, json!({ &bought: date })).await?;
    }
    item(&user, &books, json!({})).await?;
    item(&other, &books, json!({ &bought: "2020" })).await?;

    app.get("/statistics/books")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("charts", 1)
        .equals("charts.0.kind", "date")
        .equals(
            "charts.0.ranges",
            json!([
                { "from": "1965", "to": "1965", "count": 2 },
                { "from": "1966", "to": "1966", "count": 0 },
                { "from": "1967", "to": "1967", "count": 1 },
                { "from": "1968", "to": "1968", "count": 1 },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn entities_show_5_then_10_more_the_most_frequent_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = item_type("Books", 0).await?;
    let (property, authors) = authors(&books, 17).await?;
    let id = property.id.to_string();
    // The last author twice, and every other one once: they are in alphabetical order.
    for author in authors.iter().chain([&authors[16]]).rev() {
        item(&user, &books, json!({ &id: [author.id] })).await?;
    }
    let titles = |entities: Vec<Value>| -> Vec<String> {
        entities
            .iter()
            .map(|entity| entity["title"].as_str().unwrap_or_default().to_owned())
            .collect()
    };

    app.get("/statistics/books")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("charts.0.has_more", true)
        .satisfies("charts.0.entities", |entities: Vec<Value>| {
            titles(entities) == ["Author 16", "Author 00", "Author 01", "Author 02", "Author 03"]
        });

    let more = format!("/statistics/books/properties/{id}/entities");
    let next: Value = app
        .get(format!("{more}?offset=5"))
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    let entities = next["entities"].as_array().unwrap().clone();
    assert_eq!(entities.len(), 10);
    assert_eq!(titles(entities)[0], "Author 04");
    assert_eq!(next["has_more"], true);

    let last: Value = app
        .get(format!("{more}?offset=15"))
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    assert_eq!(
        titles(last["entities"].as_array().unwrap().clone()),
        ["Author 14", "Author 15"]
    );
    assert_eq!(last["has_more"], false);

    Ok(())
}

#[laravel::test]
async fn entities_as_frequent_follow_their_sort_titles(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = item_type("Books", 0).await?;
    let (property, authors) = authors(&books, 3).await?;
    let id = property.id.to_string();
    for (mut author, sort_title) in authors.into_iter().zip(["Tome 11", "Tome 9", "Tome 10"]) {
        item(&user, &books, json!({ &id: [author.id] })).await?;
        update!(author { sort_title }).await?;
    }

    app.get("/statistics/books")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("charts.0.entities.0.title", "Author 01")
        .equals("charts.0.entities.1.title", "Author 02")
        .equals("charts.0.entities.2.title", "Author 00");

    Ok(())
}

#[laravel::test]
async fn an_entity_counts_once_per_item_whatever_the_shape_of_its_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let films = item_type("Films", 0).await?;
    let (mut property, actors) = authors(&films, 2).await?;
    let link_value = LinkValue {
        label: Some("Role".into()),
        kind: PropertyKind::Text,
        entity_type_id: None,
        required: false,
        rules: None,
    };
    update!(property {
        link_value: Some(link_value)
    })
    .await?;
    let id = property.id.to_string();
    let [first, second] = [actors[0].id, actors[1].id];
    // Saved before the property associated a value, then two roles, then one actor beside another.
    item(&user, &films, json!({ &id: [first] })).await?;
    item(
        &user,
        &films,
        json!({ &id: [{ "entity": first, "value": "Neo" }, { "entity": first, "value": "Thomas" }] }),
    )
    .await?;
    item(
        &user,
        &films,
        json!({ &id: [{ "entity": first }, { "entity": second, "value": "Trinity" }] }),
    )
    .await?;

    app.get("/statistics/films")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("charts.0.entities.0.count", 3)
        .equals("charts.0.entities.1.count", 1);

    Ok(())
}

#[laravel::test]
async fn more_entities_are_only_for_an_entity_property_of_the_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, films) = (item_type("Books", 0).await?, item_type("Films", 1).await?);
    let (author, _) = authors(&books, 1).await?;
    let year = property(&books, "Year", PropertyKind::Number, 1).await?;
    let path = |item_type: &ItemType, property: &ItemTypeProperty| {
        format!("/statistics/{}/properties/{}/entities", item_type.slug, property.id)
    };

    app.get(path(&books, &author)).acting_as(&user).await.assert_ok();
    app.get(path(&books, &year)).acting_as(&user).await.assert_not_found();
    app.get(path(&films, &author)).acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn items_added_show_for_the_last_12_months_a_year_or_all_years(app: Application) -> laravel::Result<()> {
    on(&app, "2026-12-24T12:00:00Z");
    let (user, other) = (User::factory().create().await?, User::factory().create().await?);
    let (books, films) = (item_type("Books", 0).await?, item_type("Films", 1).await?);
    item_added(&user, &films, "2024-05-10T12:00:00Z").await?;
    item_added(&user, &books, "2025-12-31T12:00:00Z").await?;
    item_added(&user, &books, "2026-01-01T12:00:00Z").await?;
    item_added(&user, &books, "2026-12-01T12:00:00Z").await?;
    item_added(&user, &films, "2026-12-02T12:00:00Z").await?;
    item_added(&other, &books, "2020-12-02T12:00:00Z").await?;
    let months = |counts: &[(&str, u64)]| -> Vec<(String, u64)> {
        counts
            .iter()
            .map(|(from, count)| ((*from).to_owned(), *count))
            .collect()
    };

    for (path, period, count, columns) in [
        (
            "/statistics",
            Value::Null,
            12,
            months(&[("2026-01", 1), ("2026-12", 2)]),
        ),
        ("/statistics?period=2025", json!("2025"), 12, months(&[("2025-12", 1)])),
        (
            "/statistics?period=all",
            json!("all"),
            3,
            months(&[("2024", 1), ("2025", 1), ("2026", 3)]),
        ),
        (
            "/statistics/books?period=all",
            json!("all"),
            3,
            months(&[("2025", 1), ("2026", 2)]),
        ),
        // Before the first item, or nonsense.
        (
            "/statistics?period=2023",
            Value::Null,
            12,
            months(&[("2026-01", 1), ("2026-12", 2)]),
        ),
        (
            "/statistics?period=longer-than-any-period",
            Value::Null,
            12,
            months(&[("2026-01", 1), ("2026-12", 2)]),
        ),
        (
            "/statistics?period=soon",
            Value::Null,
            12,
            months(&[("2026-01", 1), ("2026-12", 2)]),
        ),
    ] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("added.period", period)
            .equals("added.years", json!([2026, 2025, 2024]))
            .has_count("added.columns", count)
            .satisfies("added.columns", |found: Vec<Value>| filled(&found) == columns);
    }

    Ok(())
}

#[laravel::test]
async fn years_beyond_10_are_in_round_ranges(app: Application) -> laravel::Result<()> {
    on(&app, "2026-12-24T12:00:00Z");
    let user = User::factory().create().await?;
    let books = item_type("Books", 0).await?;
    item_added(&user, &books, "2013-05-10T12:00:00Z").await?;
    item_added(&user, &books, "2026-05-10T12:00:00Z").await?;

    app.get("/statistics?period=all")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("added.columns", 8)
        .equals("added.columns.0", json!({ "from": "2012", "to": "2013", "count": 1 }))
        .equals("added.columns.7", json!({ "from": "2026", "to": "2027", "count": 1 }));

    Ok(())
}

#[laravel::test]
async fn months_are_those_of_the_browsers_time_zone(app: Application) -> laravel::Result<()> {
    // Still 2026 in Toronto, where the first item was added on December 31, 2025.
    on(&app, "2027-01-01T03:00:00Z");
    let user = User::factory().create().await?;
    let books = item_type("Books", 0).await?;
    item_added(&user, &books, "2026-01-01T03:00:00Z").await?;
    item_added(&user, &books, "2026-07-01T03:30:00Z").await?;

    app.get("/statistics?tz=America/Toronto")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("added.tz", "America/Toronto")
        .equals("added.years", json!([2026, 2025]))
        .equals("added.columns.0.from", "2026-01")
        .satisfies("added.columns", |columns: Vec<Value>| {
            filled(&columns) == [("2026-06".to_owned(), 1)]
        });

    // UTC without a time zone, or with an unknown one.
    for path in ["/statistics", "/statistics?tz=Nowhere"] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("added.tz", Value::Null)
            .equals("added.years", json!([2027, 2026]))
            .equals("added.columns.0.from", "2026-02")
            .satisfies("added.columns", |columns: Vec<Value>| {
                filled(&columns) == [("2026-07".to_owned(), 1)]
            });
    }

    Ok(())
}

#[laravel::test]
async fn another_period_reloads_the_items_added_alone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    item_type("Books", 0).await?;

    let page = app.get("/statistics/books").acting_as(&user).await.assert_inertia();
    page.reload_only(&["added"])
        .await
        .has("added.columns")
        .missing("charts")
        .missing("itemTypes");

    Ok(())
}

#[laravel::test]
async fn adding_an_item_from_the_statistics_goes_back_to_them(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = item_type("Books", 0).await?;

    for page in ["/statistics?period=all", "/statistics/books"] {
        app.post("/items")
            .acting_as(&user)
            .from(page)
            .json(json!({ "item_type_id": books.id, "values": {} }))
            .await
            .assert_redirect_to(page);
    }

    Ok(())
}
