use std::cmp::Reverse;

use app::actions::items as item_actions;
use app::models::{
    Entity, EntityField, EntityType, Gender, Header, HeaderEntry, HeaderTemplate, Item, ItemType, ItemTypeProperty,
    LogName, PropertyKind, PropertyRules, PropertyValues, TextFormat, User,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

/// Books: Title (text, required), Summary (long text), Year (number) and Read (yes/no).
async fn books() -> laravel::Result<(ItemType, Vec<ItemTypeProperty>)> {
    let item_type = create!(ItemType::factory() {
        singular: "Book",
        plural: "Books",
        slug: "books",
        position: 0,
    })
    .await?;

    let mut properties = Vec::new();
    for (position, (label, kind, required)) in (0..).zip([
        ("Title", PropertyKind::Text, true),
        ("Summary", PropertyKind::LongText, false),
        ("Year", PropertyKind::Number, false),
        ("Read", PropertyKind::Boolean, false),
    ]) {
        properties.push(
            create!(item_type.properties() {
                label,
                slug: label.to_lowercase(),
                kind,
                required,
                position,
            })
            .await?,
        );
    }

    Ok((item_type, properties))
}

/// Records, after the books and without properties.
async fn records() -> laravel::Result<ItemType> {
    create!(ItemType::factory() {
        singular: "Record",
        plural: "Records",
        slug: "records",
        position: 1,
    })
    .await
}

/// The values a form sends, by property, in the order of `books`.
fn values(properties: &[ItemTypeProperty], values: [Value; 4]) -> Value {
    Value::Object(
        properties
            .iter()
            .zip(values)
            .map(|(property, value)| (property.id.to_string(), value))
            .collect(),
    )
}

async fn item(user: &User, item_type: &ItemType, values: Value) -> laravel::Result<Item> {
    create!(Item::factory() {
        user_id: user.id,
        item_type_id: item_type.id,
        values: serde_json::from_value::<app::models::PropertyValues>(values)?,
    })
    .await
}

/// `count` items of the user, in the order of the collection when time is frozen.
async fn items(user: &User, item_type: &ItemType, count: usize) -> laravel::Result<Vec<Item>> {
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        items.push(item(user, item_type, json!({})).await?);
    }
    items.sort_by_key(|item| Reverse(item.id));

    Ok(items)
}

/// A header whose title is the property.
fn titled_by(property: &ItemTypeProperty) -> Header {
    let entry = HeaderEntry {
        property: property.id,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
        fields: Vec::new(),
    };

    Header {
        templates: vec![HeaderTemplate {
            title: vec![entry],
            subtitle: Vec::new(),
        }],
        ..Header::default()
    }
}

async fn item_entries() -> laravel::Result<Vec<Activity>> {
    Activity::query()
        .filter(Activity::log_name.eq(LogName::Items.as_str()))
        .order_by(Activity::id)
        .get()
        .await
}

#[laravel::test]
async fn the_collection_shows_the_users_items_newest_first_and_every_item_type(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (books, properties) = books().await?;
    let title = properties[0].id.to_string();
    let dune = item(&user, &books, json!({ &title: "Dune" })).await?;
    item(&other, &books, json!({ &title: "Not mine" })).await?;
    app.travel(1.minutes());
    let foundation = item(&user, &books, json!({ &title: "Foundation" })).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Collection")
        .has_count("itemTypes", 1)
        .equals("itemTypes.0.singular", "Book")
        .has_count("itemTypes.0.properties", 4)
        .has_count("items.data", 2)
        .equals("items.data.0.id", foundation.id.to_string())
        .equals("items.data.1.id", dune.id.to_string())
        .equals("items.data.1.item_type_id", books.id.to_string())
        .equals(&format!("items.data.1.values.{title}"), "Dune")
        .missing("items.data.0.user_id");

    Ok(())
}

#[laravel::test]
async fn the_collection_shows_30_items_per_page(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (books, _) = books().await?;
    let mine = items(&user, &books, 61).await?;
    items(&other, &books, 40).await?;

    for (page, expected) in (1..).zip(mine.chunks(30)) {
        let ids: Vec<_> = expected.iter().map(|item| item.id.to_string()).collect();

        app.get(format!("/?page={page}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("items.current_page", page)
            .equals("items.last_page", 3)
            .satisfies("items.data", move |shown: Vec<Value>| {
                shown.iter().map(|item| &item["id"]).eq(ids.iter())
            });
    }

    Ok(())
}

#[laravel::test]
async fn a_page_past_the_last_one_leads_to_the_last_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, _) = books().await?;
    items(&user, &books, 31).await?;

    app.get("/?page=9")
        .acting_as(&user)
        .await
        .assert_redirect_to("/?sort=created&direction=desc&page=2");

    Ok(())
}

#[laravel::test]
async fn adding_opens_the_first_page_and_editing_and_deleting_stay_on_theirs(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let title = properties[0].id.to_string();
    let mine = items(&user, &books, 31).await?;
    let path = format!("/items/{}", mine[30].id);

    app.post("/items")
        .from("/?page=2")
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": { &title: "Dune" } }))
        .await
        .assert_redirect_to("/");
    app.put(&path)
        .from("/?page=2")
        .acting_as(&user)
        .json(json!({ "values": { &title: "Dune Messiah" } }))
        .await
        .assert_redirect_to("/?page=2");
    app.delete(&path)
        .from("/?page=2")
        .acting_as(&user)
        .await
        .assert_redirect_to("/?page=2");

    Ok(())
}

#[laravel::test]
async fn the_page_learns_which_item_was_just_added(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let title = properties[0].id.to_string();

    let response = app
        .post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": { &title: "Dune" } }))
        .follow_redirects()
        .await;
    let added = Item::query().first_or_fail().await?;
    response
        .assert_inertia()
        .flash("added.id", added.id)
        .flash("added.item_type_id", books.id)
        .flash(&format!("added.values.{title}"), "Dune")
        .flash("added.image", Value::Null)
        .missing_flash("added.item_type");

    Ok(())
}

#[laravel::test]
async fn deleting_the_only_item_of_the_last_page_leads_to_the_page_before(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, _) = books().await?;
    let mine = items(&user, &books, 61).await?;

    app.delete(format!("/items/{}", mine[60].id))
        .from("/?page=3")
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("items.current_page", 2)
        .equals("items.last_page", 2)
        .has_count("items.data", 30);

    Ok(())
}

#[laravel::test]
async fn the_page_of_a_type_shows_30_of_the_users_items_of_that_type_per_page(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (books, _) = books().await?;
    let records = records().await?;
    let mine = items(&user, &books, 31).await?;
    items(&user, &records, 2).await?;
    items(&other, &books, 3).await?;

    for (page, expected) in (1..).zip(mine.chunks(30)) {
        let ids: Vec<_> = expected.iter().map(|item| item.id.to_string()).collect();

        app.get(format!("/collection/books?page={page}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .component("Collection")
            .equals("itemTypeId", books.id.to_string())
            .equals("items.total", 31)
            .equals("items.current_page", page)
            .equals("items.last_page", 2)
            .satisfies("items.data", move |shown: Vec<Value>| {
                shown.iter().map(|item| &item["id"]).eq(ids.iter())
            });
    }
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("itemTypeId", Value::Null)
        .equals("items.total", 33);

    Ok(())
}

#[laravel::test]
async fn a_page_past_the_last_one_of_a_type_leads_to_its_last_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, _) = books().await?;
    items(&user, &books, 31).await?;
    items(&user, &records().await?, 40).await?;

    app.get("/collection/books?page=3")
        .acting_as(&user)
        .await
        .assert_redirect_to("/collection/books?sort=created&direction=desc&page=2");

    Ok(())
}

#[laravel::test]
async fn the_page_of_an_unknown_type_is_not_found_and_visitors_sign_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    books().await?;

    app.get("/collection/books").await.assert_redirect_to("/login");
    app.get("/collection/comics").acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn adding_editing_and_deleting_from_the_page_of_a_type_return_to_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let title = properties[0].id.to_string();
    let records = records().await?;
    let mine = items(&user, &books, 31).await?;
    let path = format!("/items/{}", mine[30].id);
    let page = "/collection/books?page=2";

    app.post("/items")
        .from(page)
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": { &title: "Dune" } }))
        .await
        .assert_redirect_to("/collection/books");
    app.put(&path)
        .from(page)
        .acting_as(&user)
        .json(json!({ "values": { &title: "Dune Messiah" } }))
        .await
        .assert_redirect_to(page);
    app.delete(&path)
        .from(page)
        .acting_as(&user)
        .await
        .assert_redirect_to(page);
    // The page of another type wouldn't show the new item.
    app.post("/items")
        .from("/collection/books")
        .acting_as(&user)
        .json(json!({ "item_type_id": records.id, "values": {} }))
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn every_page_gives_the_menu_the_item_types_in_their_order_with_the_users_own_counts(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let records = records().await?;
    let (books, _) = books().await?;
    items(&user, &books, 2).await?;
    items(&admin, &books, 1).await?;
    items(&admin, &records, 3).await?;
    let menu = |books: u64, records: u64| {
        json!([
            { "plural": "Books", "slug": "books", "count": books },
            { "plural": "Records", "slug": "records", "count": records },
        ])
    };

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collectionMenu", menu(2, 0));
    // This page has the whole types too, in a prop of its own.
    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("collectionMenu", menu(1, 3));

    Ok(())
}

#[laravel::test]
async fn visitors_get_no_collection_menu(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    books().await?;

    app.get("/login").await.assert_inertia().has_count("collectionMenu", 0);

    Ok(())
}

#[laravel::test]
async fn users_add_an_item_with_a_value_for_each_kind(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let summary = "A desert planet.\n\nA spice.".repeat(100);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [json!("Dune"), json!(summary), json!(1965), json!(false)]),
        }))
        .await
        .assert_redirect_to("/");

    let item = Item::query().first_or_fail().await?;
    assert_eq!(item.user_id, user.id);
    assert_eq!(item.item_type_id, books.id);
    assert_eq!(
        serde_json::to_value(&*item.values)?,
        values(&properties, [json!("Dune"), json!(summary), json!(1965), json!(false)])
    );

    Ok(())
}

#[laravel::test]
async fn empty_values_are_left_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [json!("Dune"), json!("   "), json!(0), Value::Null]),
        }))
        .await
        .assert_redirect_to("/");

    let item = Item::query().first_or_fail().await?;
    assert_eq!(
        serde_json::to_value(&*item.values)?,
        json!({ properties[0].id.to_string(): "Dune", properties[2].id.to_string(): 0 })
    );

    Ok(())
}

#[laravel::test]
async fn values_are_checked_against_their_property(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let field = |index: usize| format!("values.{}", properties[index].id);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [Value::Null, json!(12), json!(19.5), json!("yes")]),
        }))
        .await
        .assert_invalid_messages(&[
            (field(0).as_str(), "errors.required"),
            (field(1).as_str(), "errors.invalid"),
            (field(2).as_str(), "errors.whole_number"),
            (field(3).as_str(), "errors.invalid"),
        ]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [json!("D".repeat(256)), Value::Null, json!("1965"), Value::Null]),
        }))
        .await
        .assert_invalid_messages(&[
            (field(0).as_str(), "errors.too_long"),
            (field(2).as_str(), "errors.invalid"),
        ]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": values(&properties, [json!("   "), Value::Null, Value::Null, Value::Null]),
        }))
        .await
        .assert_invalid_messages(&[(field(0).as_str(), "errors.required")]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({
            "item_type_id": books.id,
            "values": { properties[0].id.to_string(): "Dune", "01ARZ3NDEKTSV4RRFFQ69G5FAV": "?" },
        }))
        .await
        .assert_invalid_messages(&[("values.01ARZ3NDEKTSV4RRFFQ69G5FAV", "errors.invalid")]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV", "values": {} }))
        .await
        .assert_invalid_messages(&[("item_type_id", "errors.invalid")]);

    assert_eq!(Item::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn users_edit_and_delete_their_items(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let dune = item(
        &user,
        &books,
        values(&properties, [json!("Dune"), Value::Null, json!(1965), Value::Null]),
    )
    .await?;
    let path = format!("/items/{}", dune.id);

    app.put(&path)
        .acting_as(&user)
        .json(json!({
            "values": values(&properties, [json!("Dune Messiah"), Value::Null, Value::Null, json!(true)]),
        }))
        .await
        .assert_redirect_to("/");
    let edited = Item::find_or_fail(dune.id).await?;
    assert_eq!(
        serde_json::to_value(&*edited.values)?,
        json!({ properties[0].id.to_string(): "Dune Messiah", properties[3].id.to_string(): true })
    );

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": {} }))
        .await
        .assert_invalid_messages(&[(format!("values.{}", properties[0].id).as_str(), "errors.required")]);

    app.delete(&path).acting_as(&user).await.assert_redirect_to("/");
    assert_eq!(Item::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_item_has_a_page_with_its_type_and_its_entities(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = EntityType::factory().create().await?;
    let create_author =
        async |title: &'static str| create!(Entity::factory() { entity_type_id: authors.id, title: Some(title) }).await;
    let frank = create_author("Frank Herbert").await?;
    create_author("Isaac Asimov").await?;
    let (books, properties) = books().await?;
    records().await?;
    let author = create!(books.properties() {
        label: "Author",
        slug: "author",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(authors.id),
        position: 4,
    })
    .await?;
    let title = properties[0].id.to_string();
    let dune = item(
        &user,
        &books,
        json!({ &title: "Dune", author.id.to_string(): [frank.id] }),
    )
    .await?;

    app.get(format!("/items/{}", dune.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Items/Show")
        .equals("item.id", dune.id.to_string())
        .equals(&format!("item.values.{title}"), "Dune")
        .has("item.created_at")
        .has("item.updated_at")
        .missing("item.user_id")
        .equals("itemType.slug", "books")
        .has_count("itemType.properties", 5)
        .has_count("entityTypes", 1)
        .has_count("linkedEntities", 1)
        .equals(&format!("linkedEntities.{}.title", frank.id), "Frank Herbert");

    Ok(())
}

#[laravel::test]
async fn only_its_owner_opens_the_page_of_an_item(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (books, _) = books().await?;
    let dune = item(&other, &books, json!({})).await?;
    let path = format!("/items/{}", dune.id);

    app.get(&path).await.assert_redirect_to("/login");
    app.get(&path).acting_as(&user).await.assert_forbidden();
    item_actions::delete(dune).await?;
    app.get(&path).acting_as(&other).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn editing_an_item_from_its_page_stays_there(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, properties) = books().await?;
    let dune = item(&user, &books, json!({})).await?;
    let path = format!("/items/{}", dune.id);

    app.put(&path)
        .from(&path)
        .acting_as(&user)
        .json(json!({ "values": { properties[0].id.to_string(): "Dune" } }))
        .await
        .assert_redirect_to(&path);

    Ok(())
}

#[laravel::test]
async fn deleting_an_item_from_its_page_leads_to_the_list_it_was_opened_from(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, _) = books().await?;

    for list in [
        "/",
        "/?entity=01ARZ3NDEKTSV4RRFFQ69G5FAV&sort=title&direction=asc&page=2",
        "/collection/books",
        "/collection/books?filters%5Byear%5D=1965&sort=year&direction=desc&view=01ARZ3NDEKTSV4RRFFQ69G5FAV",
    ] {
        let path = format!("/items/{}", item(&user, &books, json!({})).await?.id);

        app.delete(&path)
            .from(&path)
            .acting_as(&user)
            .json(json!({ "back": list }))
            .await
            .assert_redirect_to(list);
    }

    Ok(())
}

#[laravel::test]
async fn deleting_an_item_never_leads_elsewhere_than_to_a_list_that_can_have_it(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (books, _) = books().await?;
    records().await?;

    for back in [
        "",
        "https://evil.example/",
        "https://evil.example/collection/books",
        "//evil.example/",
        "///evil.example/",
        "/\\evil.example/",
        "\\\\evil.example/",
        "/\t/evil.example/",
        "javascript:alert(1)",
        "data:text/html,hello",
        "/settings",
        "/collection/books/../../settings",
        "/collection/unknown",
        "/collection/records",
        "/items/01ARZ3NDEKTSV4RRFFQ69G5FAV",
        "/login?next=/",
    ] {
        let path = format!("/items/{}", item(&user, &books, json!({})).await?.id);

        app.delete(&path)
            .from(&path)
            .acting_as(&user)
            .json(json!({ "back": back }))
            .await
            .assert_redirect_to("/collection/books");
    }

    Ok(())
}

#[laravel::test]
async fn users_cannot_change_the_items_of_others(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (books, properties) = books().await?;
    let dune = item(
        &other,
        &books,
        values(&properties, [json!("Dune"), Value::Null, Value::Null, Value::Null]),
    )
    .await?;
    let path = format!("/items/{}", dune.id);

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": values(&properties, [json!("Mine"), Value::Null, Value::Null, Value::Null]) }))
        .await
        .assert_forbidden();
    app.delete(&path).acting_as(&user).await.assert_forbidden();

    let kept = Item::find_or_fail(dune.id).await?;
    assert_eq!(kept.values.get(&properties[0].id), Some(&json!("Dune")));

    Ok(())
}

#[laravel::test]
async fn adding_editing_and_deleting_an_item_are_logged(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (mut books, properties) = books().await?;
    let header = titled_by(&properties[0]);
    update!(books { header }).await?;
    let title = properties[0].id.to_string();
    let year = properties[2].id.to_string();

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": { &title: "Dune", &year: 1965 } }))
        .await
        .assert_redirect_to("/");
    let path = format!("/items/{}", Item::query().first_or_fail().await?.id);
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": { &title: "Dune Messiah", &year: 1965 } }))
        .await
        .assert_redirect_to("/");
    app.delete(&path).acting_as(&user).await.assert_redirect_to("/");

    let logged = item_entries().await?;
    let events: Vec<_> = logged
        .iter()
        .map(|activity| (activity.subject_type.clone(), activity.event.clone()))
        .collect();
    let item = || Some("item".to_owned());
    assert_eq!(
        events,
        [
            (item(), Some("created".to_owned())),
            (item(), Some("updated".to_owned())),
            (item(), Some("deleted".to_owned())),
        ]
    );

    let titles: Vec<_> = logged
        .iter()
        .map(|activity| activity.properties["title"].clone())
        .collect();
    assert_eq!(titles, ["Dune", "Dune Messiah", "Dune Messiah"]);
    for activity in &logged {
        assert_eq!(activity.causer_id.as_deref(), Some(user.id.to_string().as_str()));
        assert_eq!(activity.properties["item_type_id"], json!(books.id));
        assert_eq!(activity.properties["singular"], json!("Book"));
        assert_eq!(activity.properties["gender"], json!(Gender::Masculine));
        assert_eq!(activity.properties["labels"][&title], json!("Title"));
    }
    assert_eq!(
        logged[1].attribute_changes,
        json!({
            "old": { "values": { &title: "Dune", &year: 1965 } },
            "attributes": { "values": { &title: "Dune Messiah", &year: 1965 } },
        })
    );

    Ok(())
}

#[laravel::test]
async fn an_entry_titles_an_item_by_its_entities(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = EntityType::factory().create().await?;
    let mut ids = Vec::new();
    for title in [Some("Neil Gaiman"), None, Some("Terry Pratchett")] {
        let entity = create!(Entity::factory() { entity_type_id: authors.id, title }).await?;
        ids.push(entity.id);
    }
    let mut books = ItemType::factory().create().await?;
    let author = create!(books.properties() {
        label: "Author",
        slug: "author",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(authors.id),
        multiple: true,
        position: 0,
    })
    .await?;
    let header = titled_by(&author);
    update!(books { header }).await?;

    for linked in [&ids[..], &ids[1..2], &[]] {
        app.post("/items")
            .acting_as(&user)
            .json(json!({ "item_type_id": books.id, "values": { author.id.to_string(): linked } }))
            .await
            .assert_redirect_to("/");
    }

    let titles: Vec<_> = item_entries()
        .await?
        .iter()
        .map(|activity| activity.properties["title"].clone())
        .collect();
    assert_eq!(
        titles,
        [json!("Neil Gaiman, Terry Pratchett"), Value::Null, Value::Null],
        "an untitled entity is left out, and an untitled item says so"
    );

    Ok(())
}

#[laravel::test]
async fn an_entry_titles_an_item_by_the_fields_of_its_entities(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let publishers = EntityType::factory().create().await?;
    let number = create!(publishers.properties() {
        label: "ISBN",
        slug: "isbn",
        kind: PropertyKind::Text,
        rules: Some(PropertyRules { format: Some(TextFormat::Isbn), ..PropertyRules::default() }),
        required: false,
        position: 0,
    })
    .await?;
    let publisher = create!(Entity::factory() {
        entity_type_id: publishers.id,
        title: Some("Gollancz"),
        values: PropertyValues::from([(number.id, json!("9780306406157"))]),
    })
    .await?;
    let mut books = ItemType::factory().create().await?;
    let property = create!(books.properties() {
        label: "Publisher",
        slug: "publisher",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(publishers.id),
        position: 0,
    })
    .await?;
    let mut header = titled_by(&property);
    header.templates[0].title[0].fields = vec![EntityField {
        property: number.id,
        prefix: "no. ".to_owned(),
        suffix: String::new(),
        secondary: true,
    }];
    update!(books { header }).await?;

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": { property.id.to_string(): [publisher.id] } }))
        .await
        .assert_redirect_to("/");

    let logged = &item_entries().await?[0];
    assert_eq!(logged.properties["title"], json!("no. 978-0-306-40615-7"));
    assert_eq!(
        logged.properties["entities"][publisher.id.to_string()]["title"],
        json!("Gollancz")
    );

    Ok(())
}
