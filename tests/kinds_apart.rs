//! Items and entities, and their types, look alike but never stand for each other: not in an address, not in a form,
//! and not in what a page lists or counts.

use app::models::{Entity, EntityType, Item, ItemType, PropertyKind, PropertyValues, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// An item type and an entity type with the same names, address and position, each with a property of the same name.
async fn twins() -> laravel::Result<(ItemType, EntityType)> {
    let films = create!(ItemType::factory() { singular: "Film", plural: "Films", slug: "films", position: 0 }).await?;
    create!(films.properties() {
        label: "Name", slug: "name", kind: PropertyKind::Text, required: false, filterable: true, position: 0,
    })
    .await?;
    let entity_films =
        create!(EntityType::factory() { singular: "Film", plural: "Films", slug: "films", position: 0 }).await?;
    create!(entity_films.properties() {
        label: "Name", slug: "name", kind: PropertyKind::Text, required: false, filterable: true, position: 0,
    })
    .await?;

    Ok((films, entity_films))
}

/// A type as the wizard sends it, with one property.
fn new_type(slug: &str, property: &Value) -> Value {
    json!({
        "singular": "Book", "plural": "Books", "gender": "masculine", "slug": slug,
        "properties": [{ "label": "Name", "slug": "name", "kind": "text", "required": true }, property],
        "header": { "subtitle_position": "below", "templates": [{ "title": [{ "property": "name" }], "subtitle": [] }] },
    })
}

#[laravel::test]
async fn an_item_type_and_an_entity_type_can_have_the_same_address(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let note = json!({ "label": "Note", "slug": "note", "kind": "text", "required": false });
    for path in ["/item-types", "/entity-types"] {
        app.post(path)
            .acting_as(&admin)
            .json(new_type("books", &note))
            .await
            .assert_redirect_to(path);
        app.post(path)
            .acting_as(&admin)
            .json(new_type("books", &note))
            .await
            .assert_invalid(&["slug"]);
    }
    let item_type = ItemType::query().first_or_fail().await?;
    let entity_type = EntityType::query().first_or_fail().await?;

    app.get("/collection/books")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemTypeId", item_type.id.to_string());
    app.get("/entities/books")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("entityType.id", entity_type.id.to_string());

    Ok(())
}

#[laravel::test]
async fn an_address_refuses_the_id_of_the_other_kind(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (films, entity_films) = twins().await?;
    let item = create!(Item::factory() { user_id: admin.id, item_type_id: films.id }).await?;
    let entity = create!(Entity::factory() { entity_type_id: entity_films.id }).await?;

    for (types, id) in [("/item-types", entity_films.id), ("/entity-types", films.id)] {
        for part in ["", "/properties", "/header", "/sort-title", "/layout"] {
            app.put(format!("{types}/{id}{part}"))
                .acting_as(&admin)
                .json(json!({}))
                .await
                .assert_not_found();
        }
        app.delete(format!("{types}/{id}"))
            .acting_as(&admin)
            .await
            .assert_not_found();
    }
    for (records, id) in [("/items", entity.id), ("/entities", item.id)] {
        app.put(format!("{records}/{id}"))
            .acting_as(&admin)
            .json(json!({ "values": {} }))
            .await
            .assert_not_found();
        app.get(format!("{records}/{id}/history"))
            .acting_as(&admin)
            .await
            .assert_not_found();
        app.delete(format!("{records}/{id}"))
            .acting_as(&admin)
            .await
            .assert_not_found();
    }

    assert_eq!(ItemType::query().count().await?, 1);
    assert_eq!(EntityType::query().count().await?, 1);
    assert_eq!(Item::query().count().await?, 1);
    assert_eq!(Entity::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_form_refuses_the_id_of_the_other_kind(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (films, entity_films) = twins().await?;
    let item = create!(Item::factory() { user_id: admin.id, item_type_id: films.id }).await?;

    app.post("/items")
        .acting_as(&admin)
        .json(json!({ "item_type_id": entity_films.id, "values": {} }))
        .await
        .assert_invalid(&["item_type_id"]);
    app.post("/entities")
        .acting_as(&admin)
        .json(json!({ "entity_type_id": films.id, "values": {} }))
        .await
        .assert_invalid(&["entity_type_id"]);

    // A type keeps its own properties only.
    let name = films.properties().first_or_fail().await?;
    let entity_name = entity_films.properties().first_or_fail().await?;
    for (path, property) in [
        (format!("/item-types/{}/properties", films.id), entity_name.id),
        (format!("/entity-types/{}/properties", entity_films.id), name.id),
    ] {
        app.put(path)
            .acting_as(&admin)
            .json(json!({ "properties": [{ "id": property, "label": "Name", "slug": "name", "kind": "text" }] }))
            .await
            .assert_invalid(&["properties.0.id"]);
    }

    // A property links to entities only: never to an item type, nor to an item.
    let to_items = json!({ "label": "Film", "slug": "film", "kind": "entity", "entity_type_id": films.id });
    for path in ["/item-types", "/entity-types"] {
        app.post(path)
            .acting_as(&admin)
            .json(new_type("books", &to_items))
            .await
            .assert_invalid(&["properties.1.entity_type_id"]);
    }
    let link = create!(films.properties() {
        label: "Remake of",
        slug: "remake-of",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(entity_films.id),
        position: 1,
    })
    .await?;
    app.put(format!("/items/{}", item.id))
        .acting_as(&admin)
        .json(json!({ "values": { link.id.to_string(): [item.id] } }))
        .await
        .assert_invalid(&[format!("values.{}", link.id).as_str()]);

    // An item isn't an entity to limit the collection to.
    app.get(format!("/?entity={}", item.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn an_order_moves_the_types_of_its_own_kind_only(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (films, entity_films) = twins().await?;
    let books = create!(ItemType::factory() { slug: "books", position: 1 }).await?;
    let authors = create!(EntityType::factory() { slug: "authors", position: 1 }).await?;

    app.put("/item-types/order")
        .acting_as(&admin)
        .json(json!({ "ids": [books.id, films.id, authors.id, entity_films.id] }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(ItemType::find_or_fail(books.id).await?.position, 0);
    assert_eq!(ItemType::find_or_fail(films.id).await?.position, 1);
    assert_eq!(EntityType::find_or_fail(entity_films.id).await?.position, 0);
    assert_eq!(EntityType::find_or_fail(authors.id).await?.position, 1);

    app.put("/entity-types/order")
        .acting_as(&admin)
        .json(json!({ "ids": [authors.id, entity_films.id, films.id, books.id] }))
        .await
        .assert_redirect_to("/entity-types");
    assert_eq!(EntityType::find_or_fail(authors.id).await?.position, 0);
    assert_eq!(EntityType::find_or_fail(entity_films.id).await?.position, 1);
    assert_eq!(ItemType::find_or_fail(books.id).await?.position, 0);
    assert_eq!(ItemType::find_or_fail(films.id).await?.position, 1);

    Ok(())
}

#[laravel::test]
async fn each_page_lists_and_counts_its_own_kind_only(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (films, entity_films) = twins().await?;
    let name = films.properties().first_or_fail().await?;
    let entity_name = entity_films.properties().first_or_fail().await?;
    for title in ["Alien", "Brazil"] {
        let values = PropertyValues::from([(name.id, json!(title))]);
        create!(Item::factory() { user_id: admin.id, item_type_id: films.id, values }).await?;
    }
    let values = PropertyValues::from([(entity_name.id, json!("Alien"))]);
    create!(Entity::factory() { entity_type_id: entity_films.id, values, title: Some("Alien".to_owned()) }).await?;

    let collection = app.get("/").acting_as(&admin).await;
    collection
        .assert_inertia()
        .has_count("items.data", 2)
        .has_count("itemTypes", 1)
        .has_count("entityTypes", 1)
        .equals(
            "collectionMenu",
            json!([{ "plural": "Films", "slug": "films", "count": 2 }]),
        );
    app.get("/collection/films?filters[name]=alien")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("items.data", 1);
    app.get("/entities")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entityTypes", 1)
        .equals("entityTypes.0.entities_count", 1);
    app.get("/entities/films?filters[name]=alien")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entities.data", 1);
    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("itemTypes", 1)
        .equals("itemTypes.0.items_count", 2)
        .equals("propertyItemCounts", json!({ name.id.to_string(): 2 }));
    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entityTypes", 1)
        .equals("entityTypes.0.entities_count", 1)
        .equals("propertyEntityCounts", json!({ entity_name.id.to_string(): 1 }));

    Ok(())
}

#[laravel::test]
async fn deleting_an_item_type_leaves_the_entities(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (films, entity_films) = twins().await?;
    create!(Item::factory() { user_id: admin.id, item_type_id: films.id }).await?;
    create!(Entity::factory() { entity_type_id: entity_films.id }).await?;

    app.delete(format!("/item-types/{}", films.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/item-types");

    assert_eq!(Item::query().count().await?, 0);
    assert_eq!(Entity::query().count().await?, 1);
    assert_eq!(entity_films.properties().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn deleting_an_entity_type_leaves_the_items(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (films, entity_films) = twins().await?;
    create!(Item::factory() { user_id: admin.id, item_type_id: films.id }).await?;
    create!(Entity::factory() { entity_type_id: entity_films.id }).await?;

    app.delete(format!("/entity-types/{}", entity_films.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entity-types");

    assert_eq!(Entity::query().count().await?, 0);
    assert_eq!(Item::query().count().await?, 1);
    assert_eq!(films.properties().count().await?, 1);

    Ok(())
}
