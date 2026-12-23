//! The fields of the entities that an item type shows, in its header and on its cards: choosing them, what the
//! collection gets of them, and what the entity types take away from them.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, LogName, PropertyKind, PropertyValues,
    User,
};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

/// Entities with a name, a nationality, a birth year, a biography and a website.
async fn entity_type(plural: &str) -> laravel::Result<EntityType> {
    let entity_type = create!(EntityType::factory() { plural, slug: plural.to_lowercase() }).await?;
    for (position, (slug, kind)) in (0..).zip([
        ("name", PropertyKind::Text),
        ("nationality", PropertyKind::Text),
        ("born", PropertyKind::Number),
        ("biography", PropertyKind::LongText),
        ("website", PropertyKind::Url),
    ]) {
        create!(entity_type.properties() { label: slug, slug, kind, required: false, position }).await?;
    }

    Ok(entity_type)
}

async fn field(entity_type: &EntityType, slug: &str) -> laravel::Result<EntityTypeProperty> {
    entity_type
        .properties()
        .filter(EntityTypeProperty::slug.eq(slug))
        .first_or_fail()
        .await
}

/// Items with a title and an Author property, which links to several `authors`.
async fn item_type(plural: &str, authors: &EntityType) -> laravel::Result<ItemType> {
    let item_type = create!(ItemType::factory() { plural, slug: plural.to_lowercase() }).await?;
    create!(item_type.properties() {
        label: "Title",
        slug: "title",
        kind: PropertyKind::Text,
        required: true,
        position: 0,
    })
    .await?;
    create!(item_type.properties() {
        label: "Author",
        slug: "author",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(authors.id),
        multiple: true,
        position: 1,
    })
    .await?;

    Ok(item_type)
}

/// The Author property of an item type.
async fn author(item_type: &ItemType) -> laravel::Result<ItemTypeProperty> {
    item_type
        .properties()
        .filter(ItemTypeProperty::slug.eq("author"))
        .first_or_fail()
        .await
}

/// A layout whose left column is the author, with these `fields`.
fn layout(fields: &Value) -> Value {
    json!({ "layout": { "left": ["author"], "right": ["title"], "fields": { "author": fields } } })
}

/// What the cards of an item type show of each entity, by property id.
async fn card_fields(item_type: &ItemType) -> laravel::Result<Value> {
    let layout = ItemType::find_or_fail(item_type.id).await?.layout;

    Ok(json!(layout.expect("a layout").fields))
}

/// A header whose subtitle is the author, with these `fields`.
fn header(fields: &Value) -> Value {
    json!({ "header": { "subtitle_position": "below", "templates": [
        { "title": [{ "property": "title" }], "subtitle": [{ "property": "author", "fields": fields }] },
        { "title": [{ "property": "title" }], "subtitle": [{ "property": "author" }] },
    ] } })
}

/// The subtitle of an item type's first template.
async fn subtitle(item_type: &ItemType) -> laravel::Result<Value> {
    let header = ItemType::find_or_fail(item_type.id).await?.header;

    Ok(json!(header.templates[0].subtitle))
}

/// The type's properties as the Properties step sends them, through `edit`, which may change each one or drop it.
async fn author_fields(authors: &EntityType, edit: impl Fn(Value) -> Option<Value>) -> laravel::Result<Vec<Value>> {
    let properties = authors
        .properties()
        .order_by(EntityTypeProperty::position)
        .get()
        .await?;

    Ok(properties
        .iter()
        .map(|property| {
            json!({
                "id": property.id,
                "label": property.label,
                "slug": property.slug,
                "kind": property.kind,
                "required": property.required,
            })
        })
        .filter_map(edit)
        .collect())
}

#[laravel::test]
async fn a_header_shows_chosen_fields_of_its_entities(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let (name, nationality) = (field(&authors, "name").await?, field(&authors, "nationality").await?);

    let mut sent = header(&json!([
        { "property": nationality.id, "prefix": " · ", "suffix": " ", "secondary": true },
        { "property": name.id },
    ]));
    // The display is each field's: the one of the whole goes.
    sent["header"]["templates"][0]["subtitle"][0]["secondary"] = json!(true);
    app.put(format!("/item-types/{}/header", books.id))
        .acting_as(&admin)
        .json(sent)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals(
            "itemTypes.0.header.templates.0.subtitle.0.fields",
            json!([
                { "property": nationality.id, "prefix": " · ", "suffix": " ", "secondary": true },
                { "property": name.id, "prefix": "", "suffix": "", "secondary": false },
            ]),
        )
        .equals("itemTypes.0.header.templates.0.subtitle.0.secondary", false)
        .equals("itemTypes.0.header.templates.1.subtitle.0.fields", json!([]))
        .has_count("entityTypes.0.properties", 5);

    Ok(())
}

#[laravel::test]
async fn a_header_refuses_fields_that_its_entities_cannot_show(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let publishers = entity_type("Publishers").await?;
    let books = item_type("Books", &authors).await?;
    let (name, biography) = (field(&authors, "name").await?, field(&authors, "biography").await?);
    let (website, elsewhere) = (field(&authors, "website").await?, field(&publishers, "name").await?);
    let path = format!("/item-types/{}/header", books.id);
    let save = |form: Value| app.put(&path).acting_as(&admin).json(form);

    for (fields, key, message) in [
        (json!([{ "property": biography.id }]), "0.property", "errors.invalid"),
        (json!([{ "property": website.id }]), "0.property", "errors.invalid"),
        (json!([{ "property": elsewhere.id }]), "0.property", "errors.invalid"),
        (json!([{ "property": "name" }]), "0.property", "errors.invalid"),
        (json!([{ "prefix": "(" }]), "0.property", "errors.invalid"),
        (
            json!([{ "property": name.id }, { "property": name.id }]),
            "1.property",
            "errors.entity_field_twice",
        ),
        (
            json!([{ "property": name.id, "prefix": " ".repeat(21) }]),
            "0.prefix",
            "errors.too_long",
        ),
        (
            json!([{ "property": name.id, "suffix": "x".repeat(21) }]),
            "0.suffix",
            "errors.too_long",
        ),
    ] {
        save(header(&fields))
            .await
            .assert_invalid_messages(&[(format!("header.templates.0.subtitle.0.fields.{key}").as_str(), message)]);
    }

    // A text links to no entity.
    save(json!({ "header": { "subtitle_position": "below", "templates": [
        { "title": [{ "property": "title", "fields": [{ "property": name.id }] }] },
    ] } }))
    .await
    .assert_invalid_messages(&[("header.templates.0.title.0.fields.0.property", "errors.invalid")]);

    // Nor does any property of an entity type.
    app.put(format!("/entity-types/{}/header", authors.id))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [
            { "title": [{ "property": "name", "fields": [{ "property": name.id }] }] },
        ] } }))
        .await
        .assert_invalid_messages(&[("header.templates.0.title.0.fields.0.property", "errors.invalid")]);

    Ok(())
}

#[laravel::test]
async fn the_wizard_creates_an_item_type_with_fields(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let name = field(&authors, "name").await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(json!({
            "singular": "Book", "plural": "Books", "gender": "masculine", "slug": "books",
            "properties": [
                { "label": "Title", "slug": "title", "kind": "text", "required": true },
                { "label": "Author", "slug": "author", "kind": "entity", "entity_type_id": authors.id },
            ],
            "header": header(&json!([{ "property": name.id }]))["header"],
        }))
        .await
        .assert_redirect_to("/item-types");

    let books = ItemType::query().first_or_fail().await?;
    assert_eq!(
        subtitle(&books).await?[0]["fields"][0]["property"],
        json!(name.id),
        "saving the new properties keeps the fields"
    );

    Ok(())
}

#[laravel::test]
async fn the_collection_gets_the_fields_of_its_entities_and_nothing_else(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let (name, nationality) = (field(&authors, "name").await?, field(&authors, "nationality").await?);
    let herbert = create!(Entity::factory() {
        entity_type_id: authors.id,
        title: Some("Frank Herbert".to_owned()),
        values: PropertyValues::from([(name.id, json!("Frank Herbert")), (nationality.id, json!("American"))]),
    })
    .await?;
    let author = author(&books).await?;
    create!(Item::factory() {
        user_id: admin.id,
        item_type_id: books.id,
        values: PropertyValues::from([(author.id, json!([herbert.id]))]),
    })
    .await?;
    app.put(format!("/item-types/{}/header", books.id))
        .acting_as(&admin)
        .json(header(&json!([{ "property": nationality.id }])))
        .await
        .assert_redirect();
    let linked = format!("linkedEntities.{}", herbert.id);

    app.get("/").acting_as(&admin).await.assert_inertia().equals(
        &linked,
        json!({ "title": "Frank Herbert", "values": { nationality.id.to_string(): "American" } }),
    );

    app.put(format!("/entities/{}", herbert.id))
        .acting_as(&admin)
        .json(json!({ "values": { name.id.to_string(): "Frank Herbert", nationality.id.to_string(): "Canadian" } }))
        .await
        .assert_redirect();
    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(&format!("{linked}.values.{}", nationality.id), "Canadian");

    Ok(())
}

#[laravel::test]
async fn a_page_of_items_loads_its_entities_at_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let nationality = field(&authors, "nationality").await?;
    let author = author(&books).await?;
    app.put(format!("/item-types/{}/header", books.id))
        .acting_as(&admin)
        .json(header(&json!([{ "property": nationality.id }])))
        .await
        .assert_redirect();
    let add = async || -> laravel::Result<()> {
        let writer = create!(Entity::factory() { entity_type_id: authors.id }).await?;
        create!(Item::factory() {
            user_id: admin.id,
            item_type_id: books.id,
            values: PropertyValues::from([(author.id, json!([writer.id]))]),
        })
        .await?;
        Ok(())
    };
    let queries = Arc::new(AtomicUsize::new(0));
    let counted = queries.clone();
    db::listen(move |_| {
        counted.fetch_add(1, Ordering::Relaxed);
    });
    let count = async |items: usize| {
        queries.store(0, Ordering::Relaxed);
        app.get("/")
            .acting_as(&admin)
            .await
            .assert_inertia()
            .has_count("items.data", items)
            .has_count("linkedEntities", items);
        queries.load(Ordering::Relaxed)
    };

    add().await?;
    let for_one = count(1).await;
    for _ in 1..30 {
        add().await?;
    }

    assert!(for_one > 0);
    assert_eq!(count(30).await, for_one);

    Ok(())
}

#[laravel::test]
async fn deleting_a_field_takes_it_out_of_the_headers_once_accepted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let comics = item_type("Comics", &authors).await?;
    let films = item_type("Films", &authors).await?;
    let (name, nationality) = (field(&authors, "name").await?, field(&authors, "nationality").await?);
    for (item_type, fields) in [
        (&books, json!([{ "property": name.id }, { "property": nationality.id }])),
        (&comics, json!([{ "property": nationality.id }])),
        (&films, json!([{ "property": name.id }])),
    ] {
        app.put(format!("/item-types/{}/header", item_type.id))
            .acting_as(&admin)
            .json(header(&fields))
            .await
            .assert_redirect();
    }
    let path = format!("/entity-types/{}/properties", authors.id);
    let without = author_fields(&authors, |field| (field["slug"] != "nationality").then_some(field)).await?;
    let entries = Activity::query().count().await?;

    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(
            "fieldItemTypes",
            json!({ name.id.to_string(): ["Books", "Films"], nationality.id.to_string(): ["Books", "Comics"] }),
        );

    let key = format!("item_type_fields.{}", nationality.id);
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": without }))
        .await
        .assert_invalid_messages(&[(key.as_str(), "errors.property_in_item_types")]);
    assert_eq!(authors.properties().count().await?, 5, "nothing is saved");
    assert_eq!(subtitle(&books).await?[0]["fields"].as_array().map(Vec::len), Some(2));
    assert_eq!(Activity::query().count().await?, entries);

    // Accepting one refuses only the other.
    let without_both = author_fields(&authors, |field| {
        (field["slug"] != "nationality" && field["slug"] != "name").then_some(field)
    })
    .await?;
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": without_both, "remove_fields": [nationality.id] }))
        .await
        .assert_invalid(&[format!("item_type_fields.{}", name.id).as_str()])
        .assert_valid(&[key.as_str()]);
    assert_eq!(authors.properties().count().await?, 5);

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": without, "remove_fields": [nationality.id] }))
        .await
        .assert_redirect_to("/entity-types");
    assert_eq!(authors.properties().count().await?, 4);
    let left = subtitle(&books).await?[0]["fields"].clone();
    assert_eq!(left.as_array().map(Vec::len), Some(1));
    assert_eq!(left[0]["property"], json!(name.id));

    // Both templates of Comics show the titles now, so they are merged.
    let header = ItemType::find_or_fail(comics.id).await?.header;
    assert_eq!(header.templates.len(), 1);
    assert_eq!(header.templates[0].subtitle[0].fields, []);

    let changed: Vec<Activity> = Activity::query()
        .filter(Activity::log_name.eq(LogName::ItemTypes.as_str()))
        .order_by(Activity::id.desc())
        .limit(2)
        .get()
        .await?;
    let mut names: Vec<_> = changed.iter().map(|entry| entry.properties["name"].clone()).collect();
    names.sort_by_key(Value::to_string);
    assert_eq!(names, ["Books", "Comics"]);
    for entry in &changed {
        assert_eq!(entry.event.as_deref(), Some("updated"));
        assert_eq!(entry.causer_id.as_deref(), Some(admin.id.to_string().as_str()));
        assert!(entry.attribute_changes["attributes"]["header"].is_object());
    }

    Ok(())
}

#[laravel::test]
async fn a_field_whose_kind_no_longer_fits_leaves_the_headers_too(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let nationality = field(&authors, "nationality").await?;
    app.put(format!("/item-types/{}/header", books.id))
        .acting_as(&admin)
        .json(header(&json!([{ "property": nationality.id }])))
        .await
        .assert_redirect();
    let save = async |kind: &str, accepted: Value| -> laravel::Result<_> {
        let properties = author_fields(&authors, |mut field| {
            if field["slug"] == "nationality" {
                field["kind"] = json!(kind);
                field["label"] = json!("Country");
            }
            Some(field)
        })
        .await?;

        Ok(app
            .put(format!("/entity-types/{}/properties", authors.id))
            .acting_as(&admin)
            .json(json!({ "properties": properties, "remove_fields": accepted }))
            .await)
    };

    save("number", json!([])).await?.assert_redirect_to("/entity-types");
    assert_eq!(
        subtitle(&books).await?[0]["fields"][0]["property"],
        json!(nationality.id),
        "another label, or a kind that fits, keeps it"
    );

    let key = format!("item_type_fields.{}", nationality.id);
    save("long_text", json!([]))
        .await?
        .assert_invalid_messages(&[(key.as_str(), "errors.property_in_item_types")]);
    save("long_text", json!([nationality.id]))
        .await?
        .assert_redirect_to("/entity-types");
    assert_eq!(subtitle(&books).await?[0]["fields"], json!([]));

    Ok(())
}

#[laravel::test]
async fn a_property_that_links_elsewhere_loses_its_fields(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let publishers = entity_type("Publishers").await?;
    let name = field(&authors, "name").await?;

    for (plural, changes) in [
        ("Books", json!({ "kind": "entity", "entity_type_id": publishers.id })),
        ("Comics", json!({ "kind": "text" })),
    ] {
        let mut item_type = item_type(plural, &authors).await?;
        app.put(format!("/item-types/{}/header", item_type.id))
            .acting_as(&admin)
            .json(header(&json!([{ "property": name.id }])))
            .await
            .assert_redirect();
        item_type.load(ItemType::properties_in_order()).await?;
        let (title, author) = (&item_type.properties[0], &item_type.properties[1]);
        let mut changed = json!({ "id": author.id, "label": "Author", "slug": "author" });
        for (key, value) in changes.as_object().expect("the changes are an object") {
            changed[key] = value.clone();
        }

        app.put(format!("/item-types/{}/properties", item_type.id))
            .acting_as(&admin)
            .json(json!({ "properties": [
                { "id": title.id, "label": "Title", "slug": "title", "kind": "text", "required": true },
                changed,
            ] }))
            .await
            .assert_redirect_to("/item-types");

        let left = subtitle(&item_type).await?;
        assert_eq!(left[0]["property"], json!(author.id), "{plural} still shows it");
        assert_eq!(left[0]["fields"], json!([]), "{plural}");
    }

    Ok(())
}

#[laravel::test]
async fn a_card_shows_chosen_fields_of_its_entities(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let author = author(&books).await?;
    let (name, nationality) = (field(&authors, "name").await?, field(&authors, "nationality").await?);
    let path = format!("/item-types/{}/layout", books.id);
    let header = json!(ItemType::find_or_fail(books.id).await?.header);

    app.put(&path)
        .acting_as(&admin)
        .json(layout(&json!([
            { "property": nationality.id, "prefix": " · ", "suffix": " ", "secondary": true },
            { "property": name.id },
        ])))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("itemTypes.0.layout.left", json!([author.id]))
        .equals(
            "itemTypes.0.layout.fields",
            json!({ author.id.to_string(): [
                { "property": nationality.id, "prefix": " · ", "suffix": " ", "secondary": true },
                { "property": name.id, "prefix": "", "suffix": "", "secondary": false },
            ] }),
        )
        .equals("itemTypes.0.header", header);

    let entry = Activity::query().order_by(Activity::id.desc()).first_or_fail().await?;
    assert_eq!(entry.log_name.as_deref(), Some(LogName::ItemTypes.as_str()));
    let logged = &entry.attribute_changes["attributes"]["layout"]["fields"];
    assert_eq!(logged[author.id.to_string()].as_array().map(Vec::len), Some(2));

    // Without any field, the titles show again.
    app.put(&path)
        .acting_as(&admin)
        .json(layout(&json!([])))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(card_fields(&books).await?, json!({}));

    Ok(())
}

#[laravel::test]
async fn a_layout_refuses_fields_that_the_card_cannot_show(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let publishers = entity_type("Publishers").await?;
    let books = item_type("Books", &authors).await?;
    let (name, biography) = (field(&authors, "name").await?, field(&authors, "biography").await?);
    let (website, elsewhere) = (field(&authors, "website").await?, field(&publishers, "name").await?);
    let path = format!("/item-types/{}/layout", books.id);
    let save = |form: Value| app.put(&path).acting_as(&admin).json(form);

    for (fields, key, message) in [
        (json!([{ "property": biography.id }]), "0.property", "errors.invalid"),
        (json!([{ "property": website.id }]), "0.property", "errors.invalid"),
        (json!([{ "property": elsewhere.id }]), "0.property", "errors.invalid"),
        (json!([{ "prefix": "(" }]), "0.property", "errors.invalid"),
        (
            json!([{ "property": name.id }, { "property": name.id }]),
            "1.property",
            "errors.entity_field_twice",
        ),
        (
            json!([{ "property": name.id, "prefix": " ".repeat(21) }]),
            "0.prefix",
            "errors.too_long",
        ),
    ] {
        save(layout(&fields))
            .await
            .assert_invalid_messages(&[(format!("layout.fields.author.{key}").as_str(), message)]);
    }

    let fields = json!([{ "property": name.id }]);
    for (placed, slug, key) in [
        // A text links to no entity.
        (json!(["title"]), "title", "layout.fields.title.0.property"),
        // Only a property on the card has fields there.
        (json!(["title"]), "author", "layout.fields.author"),
        (json!(["title"]), "unknown", "layout.fields.unknown"),
    ] {
        save(json!({ "layout": { "left": placed, "fields": { slug: fields } } }))
            .await
            .assert_invalid_messages(&[(key, "errors.invalid")]);
    }
    assert_eq!(ItemType::find_or_fail(books.id).await?.layout, None);

    Ok(())
}

#[laravel::test]
async fn the_wizard_creates_an_item_type_with_fields_on_its_cards(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let name = field(&authors, "name").await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(json!({
            "singular": "Book", "plural": "Books", "gender": "masculine", "slug": "books",
            "properties": [
                { "label": "Title", "slug": "title", "kind": "text", "required": true },
                { "label": "Author", "slug": "author", "kind": "entity", "entity_type_id": authors.id },
            ],
            "header": header(&json!([]))["header"],
            "layout": layout(&json!([{ "property": name.id }]))["layout"],
        }))
        .await
        .assert_redirect_to("/item-types");

    let books = ItemType::query().first_or_fail().await?;
    let fields = card_fields(&books).await?;
    assert_eq!(
        fields[author(&books).await?.id.to_string()][0]["property"],
        json!(name.id),
        "saving the new properties keeps the fields"
    );

    Ok(())
}

#[laravel::test]
async fn a_layout_stored_without_fields_still_reads(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let author = author(&books).await?;
    app.put(format!("/item-types/{}/layout", books.id))
        .acting_as(&admin)
        .json(layout(&json!([])))
        .await
        .assert_redirect();
    let updated = db::query!("UPDATE item_types SET layout = layout - 'fields'")
        .update()
        .await?;
    assert_eq!(updated, 1);

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemTypes.0.layout.left", json!([author.id]))
        .equals("itemTypes.0.layout.fields", json!({}));

    Ok(())
}

#[laravel::test]
async fn the_collection_gets_the_fields_that_only_a_card_shows(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let (name, nationality) = (field(&authors, "name").await?, field(&authors, "nationality").await?);
    let herbert = create!(Entity::factory() {
        entity_type_id: authors.id,
        title: Some("Frank Herbert".to_owned()),
        values: PropertyValues::from([(name.id, json!("Frank Herbert")), (nationality.id, json!("American"))]),
    })
    .await?;
    create!(Item::factory() {
        user_id: admin.id,
        item_type_id: books.id,
        values: PropertyValues::from([(author(&books).await?.id, json!([herbert.id]))]),
    })
    .await?;
    app.put(format!("/item-types/{}/layout", books.id))
        .acting_as(&admin)
        .json(layout(&json!([{ "property": nationality.id }])))
        .await
        .assert_redirect();

    app.get("/").acting_as(&admin).await.assert_inertia().equals(
        &format!("linkedEntities.{}", herbert.id),
        json!({ "title": "Frank Herbert", "values": { nationality.id.to_string(): "American" } }),
    );

    Ok(())
}

#[laravel::test]
async fn deleting_a_field_takes_it_off_the_cards_once_accepted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let books = item_type("Books", &authors).await?;
    let (name, nationality) = (field(&authors, "name").await?, field(&authors, "nationality").await?);
    app.put(format!("/item-types/{}/layout", books.id))
        .acting_as(&admin)
        .json(layout(
            &json!([{ "property": name.id }, { "property": nationality.id }]),
        ))
        .await
        .assert_redirect();
    // The header shows one of them too, which names the type once.
    app.put(format!("/item-types/{}/header", books.id))
        .acting_as(&admin)
        .json(header(&json!([{ "property": name.id }])))
        .await
        .assert_redirect();
    let before = card_fields(&books).await?;
    let path = format!("/entity-types/{}/properties", authors.id);
    let without = author_fields(&authors, |field| (field["slug"] != "nationality").then_some(field)).await?;

    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(
            "fieldItemTypes",
            json!({ name.id.to_string(): ["Books"], nationality.id.to_string(): ["Books"] }),
        );
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": without }))
        .await
        .assert_invalid_messages(&[(
            format!("item_type_fields.{}", nationality.id).as_str(),
            "errors.property_in_item_types",
        )]);
    assert_eq!(card_fields(&books).await?, before, "nothing is saved");

    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": without, "remove_fields": [nationality.id] }))
        .await
        .assert_redirect_to("/entity-types");
    let left = card_fields(&books).await?[author(&books).await?.id.to_string()].clone();
    assert_eq!(left.as_array().map(Vec::len), Some(1));
    assert_eq!(left[0]["property"], json!(name.id));

    let changed = Activity::query()
        .filter(Activity::log_name.eq(LogName::ItemTypes.as_str()))
        .order_by(Activity::id.desc())
        .first_or_fail()
        .await?;
    assert_eq!(changed.event.as_deref(), Some("updated"));
    assert!(changed.attribute_changes["attributes"]["layout"].is_object());

    Ok(())
}

#[laravel::test]
async fn a_property_on_the_card_that_links_elsewhere_loses_its_fields(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = entity_type("Authors").await?;
    let publishers = entity_type("Publishers").await?;
    let mut books = item_type("Books", &authors).await?;
    let name = field(&authors, "name").await?;
    app.put(format!("/item-types/{}/layout", books.id))
        .acting_as(&admin)
        .json(layout(&json!([{ "property": name.id }])))
        .await
        .assert_redirect();
    books.load(ItemType::properties_in_order()).await?;
    let (title, author) = (&books.properties[0], &books.properties[1]);

    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": title.id, "label": "Title", "slug": "title", "kind": "text", "required": true },
            {
                "id": author.id, "label": "Author", "slug": "author", "kind": "entity",
                "entity_type_id": publishers.id,
            },
        ] }))
        .await
        .assert_redirect_to("/item-types");

    assert_eq!(card_fields(&books).await?, json!({}));
    let layout = ItemType::find_or_fail(books.id).await?.layout.expect("a layout");
    assert_eq!(layout.left, [author.id], "the card still shows it");

    Ok(())
}
