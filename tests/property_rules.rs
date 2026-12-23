//! The rules of properties: setting them, what they refuse in the values of items, of entities and of the entities of
//! an item, and what a user can save anyway.

use app::models::{
    Entity, EntityType, EntityTypeProperty, Header, HeaderEntry, HeaderTemplate, IsbnRanges, Item, ItemType,
    ItemTypeProperty, LinkValue, PropertyKind, PropertyRules, PropertyValues, TextFormat, User,
};
use app::testing::last_activity;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

const ISBN: &str = "9782070368228";
/// With a wrong check digit.
const WRONG_ISBN: &str = "978-2-07-036822-7";

#[derive(Deserialize)]
struct FormatCase {
    format: TextFormat,
    text: String,
    stored: Option<String>,
    shown: String,
}

/// `resources/js/lib/property-rules.test.ts` runs the same cases in the browser's version.
#[test]
fn a_format_stores_and_shows_a_text_as_the_page_does() {
    let cases: Vec<FormatCase> = serde_json::from_str(include_str!("fixtures/text-formats.json")).expect("the cases");

    for case in cases {
        let named = format!("{:?} {}", case.format, case.text);
        assert_eq!(case.format.normalize(&case.text), case.stored, "{named}");
        assert_eq!(
            case.format.show(&case.text, IsbnRanges::shipped()),
            case.shown,
            "{named}"
        );
    }
}

fn format(format: TextFormat) -> PropertyRules {
    PropertyRules {
        format: Some(format),
        ..PropertyRules::default()
    }
}

fn limits(min: Option<i64>, max: Option<i64>) -> PropertyRules {
    PropertyRules {
        min,
        max,
        ..PropertyRules::default()
    }
}

/// Books, with a single property.
async fn books(kind: PropertyKind, rules: impl Into<Option<PropertyRules>>) -> laravel::Result<ItemTypeProperty> {
    let books = create!(ItemType::factory() {
        singular: "Book",
        plural: "Books",
        slug: "books",
    })
    .await?;

    create!(books.properties() {
        label: "Number",
        slug: "number",
        kind,
        required: false,
        rules: rules.into(),
        position: 0,
    })
    .await
}

/// The form of a new book with this value.
fn book(property: &ItemTypeProperty, value: impl Into<Value>) -> Value {
    json!({ "item_type_id": property.item_type_id, "values": { property.id.to_string(): value.into() } })
}

fn accepting(mut form: Value, names: &[String]) -> Value {
    form["accept_format"] = json!(names);

    form
}

async fn latest_value(property: &ItemTypeProperty) -> laravel::Result<Value> {
    let item = Item::query().order_by(Item::id.desc()).first_or_fail().await?;

    Ok(item.values[&property.id].clone())
}

/// A property as the Properties dialog sends it, with these rules.
fn with_rules(property: &impl serde::Serialize, rules: Value) -> Value {
    let mut field = serde_json::to_value(property).expect("a property serializes");
    field["rules"] = rules;

    json!({ "properties": [field] })
}

#[laravel::test]
async fn administrators_set_the_rules_of_a_property(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let property = books(PropertyKind::Text, None).await?;
    let save = |kind: &str, rules: Value| {
        let mut form = with_rules(&property, rules);
        form["properties"][0]["kind"] = json!(kind);

        app.put(format!("/item-types/{}/properties", property.item_type_id))
            .acting_as(&admin)
            .json(form)
    };
    let saved =
        async || -> laravel::Result<Value> { Ok(json!(ItemTypeProperty::find_or_fail(property.id).await?.rules)) };

    // Each kind keeps its own rules only, and a format leaves no room for a length.
    let every = json!({ "format": "isbn", "min_length": 2, "max_length": 9, "min": 1, "max": 5 });
    for (kind, expected) in [
        ("text", json!({ "format": "isbn" })),
        ("long_text", json!({ "min_length": 2, "max_length": 9 })),
        ("number", json!({ "min": 1, "max": 5 })),
        ("boolean", Value::Null),
    ] {
        save(kind, every.clone()).await.assert_redirect_to("/item-types");
        assert_eq!(saved().await?, expected, "{kind}");
    }

    for (kind, rules, field, message) in [
        ("number", json!({ "min": 5, "max": 4 }), "min", "errors.min_above_max"),
        ("number", json!({ "min": 1.5 }), "min", "errors.invalid"),
        (
            "number",
            json!({ "max": 9_007_199_254_740_992_i64 }),
            "max",
            "errors.invalid",
        ),
        ("text", json!({ "format": "issn" }), "format", "errors.invalid"),
        (
            "text",
            json!({ "min_length": 5, "max_length": 4 }),
            "min_length",
            "errors.min_above_max",
        ),
        (
            "text",
            json!({ "max_length": 256 }),
            "max_length",
            "errors.between?min=1&max=255",
        ),
        (
            "long_text",
            json!({ "min_length": 0 }),
            "min_length",
            "errors.at_least?min=1",
        ),
    ] {
        save(kind, rules)
            .await
            .assert_invalid_messages(&[(&format!("properties.0.rules.{field}"), message)]);
    }
    assert_eq!(saved().await?, Value::Null);

    save("text", json!({ "max_length": 255 }))
        .await
        .assert_redirect_to("/item-types");
    save("long_text", json!({ "max_length": 5000 }))
        .await
        .assert_redirect_to("/item-types");

    Ok(())
}

#[laravel::test]
async fn a_change_of_rules_is_logged(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let of_books = books(PropertyKind::Number, limits(Some(1450), None)).await?;
    let authors = EntityType::factory().create().await?;
    let of_authors = create!(authors.properties() {
        label: "Number",
        slug: "number",
        kind: PropertyKind::Number,
        required: false,
        rules: Some(limits(Some(1450), None)),
        position: 0,
    })
    .await?;
    let rules = json!({ "min": 1450, "max": 2100 });

    for (path, form) in [
        (
            format!("/item-types/{}/properties", of_books.item_type_id),
            with_rules(&of_books, rules.clone()),
        ),
        (
            format!("/entity-types/{}/properties", authors.id),
            with_rules(&of_authors, rules.clone()),
        ),
    ] {
        app.put(path).acting_as(&admin).json(form).await.assert_redirect();
        assert_eq!(
            last_activity().await?.attribute_changes,
            json!({ "old": { "rules": { "min": 1450 } }, "attributes": { "rules": rules } })
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_number_stays_within_its_limits_whatever_is_accepted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let property = books(PropertyKind::Number, limits(Some(1450), Some(2100))).await?;
    let field = format!("values.{}", property.id);
    let accepted = [property.id.to_string()];

    for (value, message) in [
        (json!(1449), "errors.between?min=1450&max=2100"),
        (json!(19650), "errors.between?min=1450&max=2100"),
        (json!(1965.5), "errors.whole_number"),
    ] {
        app.post("/items")
            .acting_as(&user)
            .json(accepting(book(&property, value), &accepted))
            .await
            .assert_invalid_messages(&[(&field, message)]);
    }
    for value in [json!(1450), json!(2100), Value::Null] {
        app.post("/items")
            .acting_as(&user)
            .json(book(&property, value))
            .await
            .assert_redirect_to("/");
    }

    for (rules, value, message) in [
        (limits(Some(0), None), -1, "errors.at_least?min=0"),
        (limits(None, Some(10)), 11, "errors.at_most?max=10"),
    ] {
        update!(ItemTypeProperty::query().filter(ItemTypeProperty::id.eq(property.id)) { rules: Some(rules) }).await?;
        app.post("/items")
            .acting_as(&user)
            .json(accepting(book(&property, value), &accepted))
            .await
            .assert_invalid_messages(&[(&field, message)]);
    }

    Ok(())
}

#[laravel::test]
async fn a_text_keeps_its_length_and_required_its_value_whatever_is_accepted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let lengths = PropertyRules {
        min_length: Some(3),
        max_length: Some(5),
        ..PropertyRules::default()
    };
    let mut property = books(PropertyKind::Text, lengths).await?;
    let field = format!("values.{}", property.id);
    let send = |value: &str| {
        app.post("/items")
            .acting_as(&user)
            .json(accepting(book(&property, value), &[property.id.to_string()]))
    };

    send("ab")
        .await
        .assert_invalid_messages(&[(&field, "errors.min_length_other?count=3")]);
    send("abcdef")
        .await
        .assert_invalid_messages(&[(&field, "errors.max_length_other?count=5")]);
    // Characters, not bytes, and without the spaces around.
    send("  éééé  ").await.assert_redirect_to("/");
    // An optional value may still be empty.
    send(" ").await.assert_redirect_to("/");

    update!(property {
        required: true,
        rules: Some(format(TextFormat::Isbn))
    })
    .await?;
    let send = |value: &str| {
        app.post("/items")
            .acting_as(&user)
            .json(accepting(book(&property, value), &[property.id.to_string()]))
    };
    send("  ").await.assert_invalid_messages(&[(&field, "errors.required")]);
    send(&"9".repeat(256))
        .await
        .assert_invalid_messages(&[(&field, "errors.too_long")]);

    Ok(())
}

#[laravel::test]
async fn an_isbn_is_stored_without_hyphens_and_a_wrong_one_only_once_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let property = books(PropertyKind::Text, format(TextFormat::Isbn)).await?;
    let field = format!("values.{}", property.id);
    let accepted = [property.id.to_string()];

    app.post("/items")
        .acting_as(&user)
        .json(book(&property, "978-2-07-036822-8"))
        .await
        .assert_redirect_to("/");
    assert_eq!(latest_value(&property).await?, ISBN);

    app.post("/items")
        .acting_as(&user)
        .json(accepting(book(&property, WRONG_ISBN), &["another".into()]))
        .await
        .assert_invalid_messages(&[(&field, "errors.isbn")]);
    app.post("/items")
        .acting_as(&user)
        .json(accepting(book(&property, WRONG_ISBN), &accepted))
        .await
        .assert_redirect_to("/");
    assert_eq!(latest_value(&property).await?, WRONG_ISBN);

    // Accepting a right one changes nothing.
    app.post("/items")
        .acting_as(&user)
        .json(accepting(book(&property, "2 07 036822 x"), &accepted))
        .await
        .assert_redirect_to("/");
    assert_eq!(latest_value(&property).await?, "207036822X");

    // A form with an image sends what is accepted as fields of their own.
    app.post("/items")
        .acting_as(&user)
        .form([
            ("item_type_id", property.item_type_id.to_string()),
            ("values", json!({ property.id.to_string(): "123" }).to_string()),
            ("accept_format[0]", property.id.to_string()),
        ])
        .attach("image", Attachment::fake_image("cover.png", 300, 300))
        .await
        .assert_redirect_to("/");
    assert_eq!(latest_value(&property).await?, "123");

    Ok(())
}

#[laravel::test]
async fn a_new_rule_changes_no_value_until_the_next_save(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let property = books(PropertyKind::Text, None).await?;
    let item = create!(Item::factory() {
        user_id: admin.id,
        item_type_id: property.item_type_id,
        values: PropertyValues::from([(property.id, json!("12-34"))]),
    })
    .await?;

    app.put(format!("/item-types/{}/properties", property.item_type_id))
        .acting_as(&admin)
        .json(with_rules(&property, json!({ "format": "barcode" })))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(Item::find_or_fail(item.id).await?.values[&property.id], "12-34");

    let form = json!({ "values": { property.id.to_string(): "12-34" } });
    app.put(format!("/items/{}", item.id))
        .acting_as(&admin)
        .json(form.clone())
        .await
        .assert_invalid_messages(&[(&format!("values.{}", property.id), "errors.barcode")]);
    app.put(format!("/items/{}", item.id))
        .acting_as(&admin)
        .json(accepting(form, &[property.id.to_string()]))
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn the_value_of_each_entity_has_its_own_rules(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let publishers = EntityType::factory().create().await?;
    let gallimard = create!(Entity::factory() { entity_type_id: publishers.id }).await?;
    let books = ItemType::factory().create().await?;
    let property = create!(books.properties() {
        label: "Editions",
        slug: "editions",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(publishers.id),
        multiple: true,
        link_value: Some(LinkValue {
            label: Some("ISBN".into()),
            kind: PropertyKind::Text,
            entity_type_id: None,
            required: false,
            rules: None,
        }),
        position: 0,
    })
    .await?;
    let save = |link_value: Value| {
        let mut form = with_rules(&property, Value::Null);
        form["properties"][0]["link_value"] = link_value;

        app.put(format!("/item-types/{}/properties", books.id))
            .acting_as(&admin)
            .json(form)
    };
    let send = |values: &[Value], accepted: &[String]| {
        let rows: Vec<Value> = values
            .iter()
            .map(|value| json!({ "entity": gallimard.id, "value": value }))
            .collect();

        app.post("/items")
            .acting_as(&admin)
            .json(accepting(book(&property, rows), accepted))
    };
    let row = |row: usize| format!("{}.{row}", property.id);

    save(json!({ "label": "Copies", "kind": "number", "rules": { "min": 2, "max": 1 } }))
        .await
        .assert_invalid_messages(&[("properties.0.link_value.rules.min", "errors.min_above_max")]);

    save(json!({ "label": "ISBN", "kind": "text", "rules": { "format": "isbn", "min": 2 } }))
        .await
        .assert_redirect_to("/item-types");
    let stored = ItemTypeProperty::find_or_fail(property.id).await?.link_value;
    assert_eq!(json!(stored)["rules"], json!({ "format": "isbn" }));

    let values = [json!("978 2070368228"), json!(WRONG_ISBN), json!(null), json!("12")];
    send(&values, &[row(3), property.id.to_string()])
        .await
        .assert_invalid_messages(&[(&format!("values.{}", row(1)), "errors.isbn")]);
    send(&values, &[row(1), row(3)]).await.assert_redirect_to("/");
    assert_eq!(
        latest_value(&property).await?,
        json!([
            { "entity": gallimard.id, "value": ISBN },
            { "entity": gallimard.id, "value": WRONG_ISBN },
            { "entity": gallimard.id },
            { "entity": gallimard.id, "value": "12" },
        ])
    );

    Ok(())
}

/// Books shared by every user, titled by their ISBN.
async fn titled_by_number(rules: Option<PropertyRules>) -> laravel::Result<(EntityType, EntityTypeProperty)> {
    let mut editions = EntityType::factory().create().await?;
    let property = create!(editions.properties() {
        label: "Number",
        slug: "number",
        kind: PropertyKind::Text,
        required: false,
        rules,
        position: 0,
    })
    .await?;
    let header = Header {
        templates: vec![HeaderTemplate {
            title: vec![HeaderEntry {
                property: property.id,
                prefix: String::new(),
                suffix: String::new(),
                secondary: false,
                fields: vec![],
            }],
            subtitle: vec![],
        }],
        ..Header::default()
    };
    update!(editions { header }).await?;

    Ok((editions, property))
}

#[laravel::test]
async fn an_entity_follows_the_rules_and_takes_the_format_in_its_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (editions, property) = titled_by_number(Some(format(TextFormat::Isbn))).await?;
    let id = property.id.to_string();
    let form = |value: &str, accepted: &[String]| {
        accepting(
            json!({ "entity_type_id": editions.id, "values": { &id: value } }),
            accepted,
        )
    };

    app.post("/entities")
        .acting_as(&user)
        .json(form(WRONG_ISBN, &[]))
        .await
        .assert_invalid_messages(&[(&format!("values.{id}"), "errors.isbn")]);
    app.post("/entities")
        .acting_as(&user)
        .json(form("978 2070368228", &[]))
        .await
        .assert_ok();
    let entity = Entity::query().first_or_fail().await?;
    assert_eq!(entity.values[&property.id], ISBN);
    assert_eq!(entity.title.as_deref(), Some("978-2-07-036822-8"));

    // A card copies the digits only.
    for (search, count) in [
        (ISBN, 1),
        ("978-2-07", 1),
        ("978%202070", 1),
        ("9782-07", 1),
        ("2-07-036822-X", 0),
    ] {
        app.get(format!("/entities/{}/options?search={search}", editions.slug))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_json_count_at("entities", count);
    }

    app.put(format!("/entities/{}", entity.id))
        .acting_as(&user)
        .json(form("9782070368227", std::slice::from_ref(&id)))
        .await
        .assert_redirect();
    let entity = Entity::query().first_or_fail().await?;
    assert_eq!(entity.title.as_deref(), Some("9782070368227"));

    Ok(())
}

#[laravel::test]
async fn a_new_format_gives_the_entities_their_titles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (editions, property) = titled_by_number(None).await?;
    let entity = create!(Entity::factory() {
        entity_type_id: editions.id,
        values: PropertyValues::from([(property.id, json!(ISBN))]),
        title: Some(ISBN.to_owned()),
    })
    .await?;

    for (rules, title) in [
        (json!({ "format": "isbn" }), "978-2-07-036822-8"),
        (json!({ "format": "barcode" }), ISBN),
    ] {
        app.put(format!("/entity-types/{}/properties", editions.id))
            .acting_as(&admin)
            .json(with_rules(&property, rules))
            .await
            .assert_redirect_to("/entity-types");
        assert_eq!(Entity::find_or_fail(entity.id).await?.title.as_deref(), Some(title));
    }

    Ok(())
}
