//! Properties that link items to entities: defining them, saving items with them, and what the links refuse.

use app::models::{Entity, EntityType, Item, ItemType, ItemTypeProperty, LogName, PropertyKind, PropertyValues, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

/// Authors, with a name, their title, and a nationality.
async fn authors() -> laravel::Result<EntityType> {
    entity_type("Author").await
}

async fn entity_type(singular: &str) -> laravel::Result<EntityType> {
    let entity_type = create!(EntityType::factory() {
        singular,
        plural: format!("{singular}s"),
        slug: format!("{}s", singular.to_lowercase()),
    })
    .await?;
    let mut ids = Vec::new();
    for (position, slug) in (0..).zip(["name", "nationality"]) {
        let property = create!(entity_type.properties() {
            label: slug,
            slug,
            kind: PropertyKind::Text,
            required: false,
            position,
        })
        .await?;
        ids.push(property.id);
    }
    let mut entity_type = entity_type;
    laravel::model::update!(entity_type {
        header: serde_json::from_value::<app::models::Header>(json!({
            "subtitle_position": "below",
            "templates": [{ "title": [{ "property": ids[0], "prefix": "", "suffix": "" }], "subtitle": [] }],
        }))?,
    })
    .await?;

    Ok(entity_type)
}

async fn entity(entity_type: &EntityType, title: &str) -> laravel::Result<Entity> {
    create!(Entity::factory() {
        entity_type_id: entity_type.id,
        title: Some(title.to_owned()),
        sort_title: Some(title.to_owned()),
    })
    .await
}

/// Books with a title and an Author property, which links to `authors`.
async fn books(
    authors: &EntityType,
    multiple: bool,
) -> laravel::Result<(ItemType, ItemTypeProperty, ItemTypeProperty)> {
    let books = create!(ItemType::factory() {
        singular: "Book",
        plural: "Books",
        slug: "books",
    })
    .await?;
    let title = create!(books.properties() {
        label: "Title",
        slug: "title",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;
    let author = create!(books.properties() {
        label: "Author",
        slug: "author",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(authors.id),
        multiple,
        position: 1,
    })
    .await?;

    Ok((books, title, author))
}

async fn item(
    user: &User,
    item_type: &ItemType,
    author: &ItemTypeProperty,
    entities: &[&Entity],
) -> laravel::Result<Item> {
    let ids: Vec<_> = entities.iter().map(|entity| entity.id).collect();
    create!(Item::factory() {
        user_id: user.id,
        item_type_id: item_type.id,
        values: PropertyValues::from([(author.id, json!(ids))]),
    })
    .await
}

/// The Author property as the Properties step sends it, with `changes`.
fn author_fields(author: &ItemTypeProperty, changes: Value) -> Value {
    let mut fields = json!({
        "id": author.id,
        "label": "Author",
        "slug": "author",
        "kind": "entity",
        "required": false,
        "entity_type_id": author.entity_type_id,
        "multiple": author.multiple,
    });
    for (key, value) in changes.as_object().expect("the changes are an object") {
        fields[key] = value.clone();
    }

    fields
}

fn title_fields(title: &ItemTypeProperty) -> Value {
    json!({ "id": title.id, "label": "Title", "slug": "title", "kind": "text", "required": false })
}

async fn last_entry(log: LogName) -> laravel::Result<Activity> {
    Activity::query()
        .filter(Activity::log_name.eq(log.as_str()))
        .order_by(Activity::id.desc())
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_property_of_an_item_type_links_to_an_entity_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    let (books, title, author) = books(&authors, false).await?;
    let path = format!("/item-types/{}/properties", books.id);
    let save = |fields: Value| {
        app.put(&path)
            .acting_as(&admin)
            .json(json!({ "properties": [title_fields(&title), fields] }))
    };

    save(author_fields(&author, json!({ "multiple": true })))
        .await
        .assert_redirect_to("/item-types");
    let saved = ItemTypeProperty::find_or_fail(author.id).await?;
    assert_eq!(saved.kind, PropertyKind::Entity);
    assert_eq!(saved.entity_type_id, Some(authors.id));
    assert!(saved.multiple);
    let entry = last_entry(LogName::ItemTypes).await?;
    assert_eq!(entry.attribute_changes["attributes"]["multiple"], true);

    save(author_fields(&author, json!({ "entity_type_id": null })))
        .await
        .assert_invalid_messages(&[("properties.1.entity_type_id", "errors.required")]);
    save(author_fields(
        &author,
        json!({ "entity_type_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV" }),
    ))
    .await
    .assert_invalid_messages(&[("properties.1.entity_type_id", "errors.invalid")]);

    // Another kind has neither an entity type nor several values, whatever the form sends.
    save(author_fields(&author, json!({ "kind": "text", "multiple": true })))
        .await
        .assert_redirect_to("/item-types");
    let saved = ItemTypeProperty::find_or_fail(author.id).await?;
    assert_eq!((saved.entity_type_id, saved.multiple), (None, false));

    Ok(())
}

#[laravel::test]
async fn an_entity_property_can_be_in_the_header(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(json!({
            "singular": "Book",
            "plural": "Books",
            "gender": "masculine",
            "slug": "books",
            "properties": [
                { "label": "Author", "slug": "author", "kind": "entity", "required": true, "entity_type_id": authors.id },
            ],
            "header": {
                "subtitle_position": "below",
                "templates": [{ "title": [{ "property": "author", "prefix": "", "suffix": "" }], "subtitle": [] }],
            },
        }))
        .await
        .assert_redirect_to("/item-types");

    let created = ItemType::query().first_or_fail().await?;
    assert_eq!(created.header.templates[0].title.len(), 1);

    Ok(())
}

#[laravel::test]
async fn an_item_keeps_the_order_of_its_entities(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let (books, _, author) = books(&authors, true).await?;
    let gaiman = entity(&authors, "Neil Gaiman").await?;
    let pratchett = entity(&authors, "Terry Pratchett").await?;
    let field = author.id.to_string();

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": { &field: [pratchett.id, gaiman.id] } }))
        .await
        .assert_redirect_to("/");
    let saved = Item::query().first_or_fail().await?;
    assert_eq!(saved.values[&author.id], json!([pratchett.id, gaiman.id]));

    // Without any entity, the property has no value.
    app.put(format!("/items/{}", saved.id))
        .acting_as(&user)
        .json(json!({ "values": { &field: [] } }))
        .await
        .assert_redirect_to("/");
    assert!(Item::find_or_fail(saved.id).await?.values.is_empty());

    Ok(())
}

#[laravel::test]
async fn an_item_links_only_to_entities_its_property_accepts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let publishers = entity_type("Publisher").await?;
    let (books, _, author) = books(&authors, true).await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    let asimov = entity(&authors, "Isaac Asimov").await?;
    let chilton = entity(&publishers, "Chilton Books").await?;
    let deleted = entity(&authors, "Nobody").await?;
    let deleted_id = deleted.id;
    deleted.delete().await?;
    let id = author.id;
    let field = format!("values.{id}");
    let add = |value: Value| {
        app.post("/items")
            .acting_as(&user)
            .json(json!({ "item_type_id": books.id, "values": { id.to_string(): value } }))
    };

    // In a property that takes several, the error is under the row that has it.
    let (whole, first, second) = (field.clone(), format!("{field}.0"), format!("{field}.1"));
    for (refused, key) in [
        (json!([deleted_id]), &first),
        (json!([herbert.id, chilton.id]), &second),
        (json!([herbert.id, herbert.id]), &second),
        (json!([herbert.id.to_string().to_uppercase()]), &first),
        (json!(["Frank Herbert"]), &first),
        (json!([12]), &first),
        (json!([{ "entity": herbert.id, "value": "A value" }]), &first),
        (json!(herbert.id), &whole),
        (json!("Frank Herbert"), &whole),
    ] {
        add(refused)
            .await
            .assert_invalid_messages(&[(key.as_str(), "errors.invalid")]);
    }

    let mut author = author;
    laravel::model::update!(author { multiple: false }).await?;
    add(json!([herbert.id, asimov.id]))
        .await
        .assert_invalid_messages(&[(field.as_str(), "errors.invalid")]);

    laravel::model::update!(author { required: true }).await?;
    add(json!([]))
        .await
        .assert_invalid_messages(&[(field.as_str(), "errors.required")]);
    assert_eq!(Item::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_collection_gets_the_entity_types_and_the_titles_of_its_own_entities(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let authors = authors().await?;
    let (books, _, author) = books(&authors, true).await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    let asimov = entity(&authors, "Isaac Asimov").await?;
    let untitled = create!(Entity::factory() { entity_type_id: authors.id }).await?;
    item(&user, &books, &author, &[&herbert, &untitled]).await?;
    item(&other, &books, &author, &[&asimov]).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entityTypes.0.plural", "Authors")
        .has_count("entityTypes.0.properties", 2)
        .equals(
            "linkedEntities",
            json!({
                herbert.id.to_string(): { "title": "Frank Herbert", "values": {} },
                untitled.id.to_string(): { "title": null, "values": {} },
            }),
        );

    Ok(())
}

#[laravel::test]
async fn each_page_of_the_collection_gets_the_titles_of_its_own_items(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let (books, _, author) = books(&authors, true).await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    let asimov = entity(&authors, "Isaac Asimov").await?;
    let oldest = item(&user, &books, &author, &[&herbert]).await?;
    app.travel(1.minutes());
    for _ in 0..30 {
        item(&user, &books, &author, &[&asimov]).await?;
    }

    app.get("/?page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("items.data", 1)
        .equals("items.data.0.id", oldest.id.to_string())
        .equals(
            "linkedEntities",
            json!({ herbert.id.to_string(): { "title": "Frank Herbert", "values": {} } }),
        );
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("items.data", 30)
        .equals(
            "linkedEntities",
            json!({ asimov.id.to_string(): { "title": "Isaac Asimov", "values": {} } }),
        );

    Ok(())
}

#[laravel::test]
async fn the_collection_limited_to_an_entity_keeps_it_across_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let (books, _, author) = books(&authors, true).await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    let asimov = entity(&authors, "Isaac Asimov").await?;
    for _ in 0..31 {
        item(&user, &books, &author, &[&herbert]).await?;
        item(&user, &books, &author, &[&asimov]).await?;
    }
    let path = format!("/?entity={}", herbert.id);

    let next_page = format!("?entity={}&sort=created&direction=desc&page=2", herbert.id);
    app.get(&path)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entity.id", herbert.id.to_string())
        .equals("items.total", 31)
        .has_count("items.data", 30)
        .satisfies("items.next_page_url", move |url: String| url.ends_with(&next_page));
    app.get(format!("{path}&page=9"))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("{path}&sort=created&direction=desc&page=2"));

    // The new item may not use the entity.
    app.post("/items")
        .from(&path)
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": {} }))
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn the_collection_limited_to_an_entity_without_items_is_empty(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let (books, _, author) = books(&authors, true).await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    let asimov = entity(&authors, "Isaac Asimov").await?;
    item(&user, &books, &author, &[&asimov]).await?;
    let last = item(&user, &books, &author, &[&herbert]).await?;

    app.delete(format!("/items/{}", last.id))
        .from(&format!("/?entity={}", herbert.id))
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("entity.id", herbert.id.to_string())
        .equals("items.total", 0);

    Ok(())
}

#[laravel::test]
async fn an_unknown_entity_leads_to_the_whole_collection(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let deleted = entity(&authors().await?, "Frank Herbert").await?;
    let id = deleted.id;
    deleted.delete().await?;

    for entity in [id.to_string(), "frank-herbert".into()] {
        app.get(format!("/?entity={entity}"))
            .acting_as(&user)
            .await
            .assert_redirect_to("/");
    }
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entity", Value::Null);

    Ok(())
}

#[laravel::test]
async fn renaming_an_entity_renames_it_on_the_items(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authors = authors().await?;
    let (books, _, author) = books(&authors, false).await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    item(&user, &books, &author, &[&herbert]).await?;
    authors.load(EntityType::properties_in_order()).await?;

    app.put(format!("/entities/{}", herbert.id))
        .acting_as(&user)
        .json(json!({ "values": { authors.properties[0].id.to_string(): "Franklin Herbert" } }))
        .await
        .assert_redirect();
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals(&format!("linkedEntities.{}.title", herbert.id), "Franklin Herbert");

    Ok(())
}

#[laravel::test]
async fn the_options_are_the_first_twenty_matches_in_order(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let publishers = entity_type("Publisher").await?;
    let first_writer = entity(&authors, "Writer 00").await?;
    for number in 1..25 {
        entity(&authors, &format!("Writer {number:02}")).await?;
    }
    let zola = entity(&authors, "Émile Zola").await?;
    entity(&authors, "100% Rust").await?;
    entity(&publishers, "Emile Editions").await?;
    let search = |query: &str| {
        app.get(format!("/entities/authors/options?search={query}"))
            .acting_as(&user)
    };

    app.get("/entities/authors/options")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("entities", 20)
        .assert_json_path("entities.1.id", zola.id.to_string());
    search("EMILE%20z")
        .await
        .assert_json_count_at("entities", 1)
        .assert_json_path("entities.0.id", zola.id.to_string());
    search("0%25%20r").await.assert_json_count_at("entities", 1);
    search("_").await.assert_json_count_at("entities", 0);
    // Those left out make room for others.
    search(&format!("&except[]={}", zola.id))
        .await
        .assert_json_count_at("entities", 20)
        .assert_json_path("entities.1.id", first_writer.id.to_string());
    search("nobody").await.assert_json_count_at("entities", 0);
    app.get("/entities/authors/options").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_options_search_even_a_single_entity(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let search = |query: &str| {
        app.get(format!("/entities/authors/options?search={query}"))
            .acting_as(&user)
    };

    search("").await.assert_ok().assert_json_count_at("entities", 0);
    search("elisa").await.assert_ok().assert_json_count_at("entities", 0);

    entity(&authors, "Élisabeth Vonarburg").await?;

    search("").await.assert_json_count_at("entities", 1);
    search("elisa").await.assert_json_count_at("entities", 1);
    search("asimov").await.assert_json_count_at("entities", 0);

    Ok(())
}

#[laravel::test]
async fn an_entity_added_from_an_item_comes_back_in_json(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut authors = authors().await?;
    authors.load(EntityType::properties_in_order()).await?;
    let name = authors.properties[0].id.to_string();
    let add = |accept_duplicate: bool| {
        app.post("/entities").acting_as(&user).json(json!({
            "entity_type_id": authors.id,
            "values": { &name: "Brian Herbert" },
            "accept_duplicate": accept_duplicate,
        }))
    };

    let response = add(false).await;
    let added = Entity::query().first_or_fail().await?;
    response
        .assert_ok()
        .assert_json_path("id", added.id.to_string())
        .assert_json_path(&format!("values.{name}"), "Brian Herbert");

    add(false)
        .await
        .assert_invalid_messages(&[("duplicate", "Brian Herbert")]);
    add(true).await.assert_ok();
    assert_eq!(Entity::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn an_entity_that_items_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other = User::factory().create().await?;
    let authors = authors().await?;
    let (books, _, author) = books(&authors, true).await?;
    let asimov = entity(&authors, "Isaac Asimov").await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    item(&other, &books, &author, &[&asimov, &herbert]).await?;
    let last = item(&admin, &books, &author, &[&herbert]).await?;

    app.get("/entities/authors")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(
            "itemCounts",
            json!({ asimov.id.to_string(): 1, herbert.id.to_string(): 2 }),
        )
        .equals("ownItemCounts", json!({ herbert.id.to_string(): 1 }));
    app.get("/entities/authors")
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("itemCounts", json!({}))
        .equals(
            "ownItemCounts",
            json!({ asimov.id.to_string(): 1, herbert.id.to_string(): 1 }),
        );

    let path = format!("/entities/{}", herbert.id);
    app.delete(&path)
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_invalid_messages(&[("entity", "errors.entity_in_use")]);

    Item::query().filter(Item::id.ne(last.id)).delete().await?;
    app.delete(&path)
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_invalid_messages(&[("entity", "errors.entity_in_use")]);
    last.delete().await?;
    app.delete(&path).acting_as(&admin).await.assert_redirect();
    assert_eq!(Entity::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_entity_type_that_a_property_links_to_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    let (_, _, author) = books(&authors, false).await?;
    let path = format!("/entity-types/{}", authors.id);

    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("linkedItemTypes", json!({ authors.id.to_string(): ["Books"] }));
    app.delete(&path)
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_invalid_messages(&[("entity_type", "errors.entity_type_in_use")]);

    author.delete().await?;
    app.delete(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entity-types");

    Ok(())
}

#[laravel::test]
async fn a_property_that_items_use_keeps_its_links(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let publishers = entity_type("Publisher").await?;
    let (books, title, author) = books(&authors, true).await?;
    let asimov = entity(&authors, "Isaac Asimov").await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    let several = item(&user, &books, &author, &[&asimov, &herbert]).await?;
    item(&user, &books, &author, &[&herbert]).await?;
    let save = |changes: Value| {
        app.put(format!("/item-types/{}/properties", books.id))
            .acting_as(&admin)
            .json(json!({ "properties": [title_fields(&title), author_fields(&author, changes)] }))
    };

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(&format!("propertyItemCounts.{}", author.id), 2)
        .equals("severalValuesItemCounts", json!({ author.id.to_string(): 1 }))
        .has_count("entityTypes", 2);

    save(json!({ "kind": "text" }))
        .await
        .assert_invalid_messages(&[("properties.1.kind", "errors.property_in_use")]);
    save(json!({ "entity_type_id": publishers.id }))
        .await
        .assert_invalid_messages(&[("properties.1.entity_type_id", "errors.property_in_use")]);
    save(json!({ "multiple": false }))
        .await
        .assert_invalid_messages(&[("properties.1.multiple", "errors.property_has_several")]);
    save(json!({ "label": "Authors" }))
        .await
        .assert_redirect_to("/item-types");

    several.delete().await?;
    save(json!({ "multiple": false }))
        .await
        .assert_redirect_to("/item-types");

    Ok(())
}

#[laravel::test]
async fn an_items_entry_keeps_the_titles_its_entities_had(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let (books, _, author) = books(&authors, true).await?;
    let herbert = entity(&authors, "Frank Herbert").await?;
    let asimov = entity(&authors, "Isaac Asimov").await?;
    let field = author.id.to_string();
    let dune = item(&user, &books, &author, &[&herbert]).await?;
    let path = format!("/items/{}", dune.id);

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": books.id, "values": { &field: [herbert.id] } }))
        .await
        .assert_redirect_to("/");
    let entry = last_entry(LogName::Items).await?;
    assert_eq!(entry.event.as_deref(), Some("created"));
    assert_eq!(
        entry.properties["entities"][herbert.id.to_string()]["title"],
        "Frank Herbert"
    );

    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": { &field: [asimov.id] } }))
        .await
        .assert_redirect_to("/");
    let entry = last_entry(LogName::Items).await?;
    assert_eq!(entry.event.as_deref(), Some("updated"));
    assert_eq!(entry.attribute_changes["old"]["values"][&field], json!([herbert.id]));
    assert_eq!(
        entry.attribute_changes["attributes"]["values"][&field],
        json!([asimov.id])
    );
    let names = json!({
        herbert.id.to_string(): { "title": "Frank Herbert", "singular": "Author" },
        asimov.id.to_string(): { "title": "Isaac Asimov", "singular": "Author" },
    });
    assert_eq!(entry.properties["entities"], names);

    // Saving the same values again changes nothing.
    let entries = Activity::query().count().await?;
    app.put(&path)
        .acting_as(&user)
        .json(json!({ "values": { &field: [asimov.id] } }))
        .await
        .assert_redirect_to("/");
    assert_eq!(Activity::query().count().await?, entries);

    app.delete(&path).acting_as(&user).await.assert_redirect_to("/");
    let entry = last_entry(LogName::Items).await?;
    assert_eq!(entry.event.as_deref(), Some("deleted"));
    assert_eq!(
        entry.properties["entities"][asimov.id.to_string()]["title"],
        "Isaac Asimov"
    );

    Ok(())
}
