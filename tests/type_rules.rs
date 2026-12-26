//! The validation rules of item types and of entity types, between their properties: setting them, what they refuse in
//! the values of items and of entities, one or several at once, and what becomes of them when the properties change.

use std::collections::{BTreeMap, HashMap};

use app::models::{
    Entity, EntityType, Item, ItemType, ItemTypeProperty, LinkedItemTypes, PropertyKind, PropertyValues,
    SharedProperty, TypeRules, User, named,
};
use app::testing::{activities, last_activity};
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Fixture {
    properties: Vec<FixtureProperty>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct FixtureProperty {
    slug: String,
    label: String,
    kind: PropertyKind,
    #[serde(default)]
    multiple: bool,
    #[serde(default)]
    required: bool,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    rules: Value,
    values: HashMap<String, Value>,
    errors: BTreeMap<String, String>,
}

/// `resources/js/lib/type-rules.test.ts` runs the same cases in the browser's version.
#[laravel::test]
async fn the_rules_refuse_the_same_values_as_the_page(_app: Application) -> laravel::Result<()> {
    let fixture: Fixture = serde_json::from_str(include_str!("fixtures/type-rules.json"))?;
    let books = ItemType::factory().create().await?;
    for (position, property) in (0..).zip(fixture.properties) {
        create!(books.properties() {
            label: property.label,
            slug: property.slug,
            kind: property.kind,
            multiple: property.multiple,
            required: property.required,
            position,
        })
        .await?;
    }
    let properties = books.properties().get().await?;
    let slug_of = |id: Ulid| {
        properties
            .iter()
            .find(|property| property.id == id)
            .map(|one| &one.slug)
    };

    for case in fixture.cases {
        let rules = TypeRules::resolve(serde_json::from_value(case.rules)?, &named(&properties))?.expect("the rules");
        let errors: BTreeMap<String, String> = rules
            .errors(&properties, |id| case.values.get(slug_of(id)?))
            .into_iter()
            .map(|(field, message)| {
                let id = field.strip_prefix("values.").and_then(|id| id.parse().ok());

                (
                    id.and_then(slug_of).map_or(field, |slug| format!("values.{slug}")),
                    message,
                )
            })
            .collect();
        // That of a required property isn't up to the rules.
        let expected: BTreeMap<_, _> = case
            .errors
            .into_iter()
            .filter(|(_, message)| message != "errors.required")
            .collect();
        assert_eq!(errors, expected, "{}", case.name);
    }

    Ok(())
}

/// A type with these properties, by slug and kind, none required, and an administrator.
async fn item_type(plural: &str, properties: &[(&str, PropertyKind)]) -> laravel::Result<ItemType> {
    let item_type = create!(ItemType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
    })
    .await?;
    for (position, (slug, kind)) in (0..).zip(properties) {
        create!(item_type.properties() {
            label: slug.to_uppercase(),
            slug: *slug,
            kind: *kind,
            required: false,
            position,
        })
        .await?;
    }

    ItemType::find_with_properties(item_type.id).await
}

/// Books with a title or a series, a volume in a series, and a rating once read.
async fn books() -> laravel::Result<ItemType> {
    let books = item_type(
        "Books",
        &[
            ("title", PropertyKind::Text),
            ("series", PropertyKind::Text),
            ("volume", PropertyKind::Number),
            ("read", PropertyKind::Boolean),
            ("rating", PropertyKind::Number),
        ],
    )
    .await?;

    with_rules(books, rules_of_books()).await
}

fn rules_of_books() -> Value {
    json!([
        { "rule": "at_least_one", "properties": ["title", "series"] },
        { "rule": "required_when", "property": "series", "is": "filled", "properties": ["volume"] },
        { "rule": "required_when", "property": "read", "is": "yes", "properties": ["rating"] },
    ])
}

async fn with_rules(mut item_type: ItemType, rules: Value) -> laravel::Result<ItemType> {
    let validation = TypeRules::resolve(serde_json::from_value(rules)?, &named(&item_type.properties))?;
    update!(item_type { validation }).await?;

    ItemType::find_with_properties(item_type.id).await
}

fn id(item_type: &ItemType, slug: &str) -> Ulid {
    let property = item_type.properties.iter().find(|property| property.slug == slug);

    property.expect("a property with this slug").id
}

/// The values of an item, by slug.
fn values(item_type: &ItemType, values: Value) -> HashMap<String, Value> {
    let values: HashMap<String, Value> = serde_json::from_value(values).expect("an object");

    values
        .into_iter()
        .map(|(slug, value)| (id(item_type, &slug).to_string(), value))
        .collect()
}

/// The rules of a type as it stores them, with the slugs that its properties have now.
async fn stored(item_type: &ItemType) -> laravel::Result<Value> {
    let item_type = ItemType::find_with_properties(item_type.id).await?;
    let mut rules = json!(item_type.validation).to_string();
    for property in &item_type.properties {
        rules = rules.replace(&property.id.to_string(), &property.slug);
    }

    Ok(serde_json::from_str(&rules)?)
}

/// The properties as the Properties dialog sends them.
fn fields(item_type: &ItemType) -> Vec<Value> {
    item_type.properties.iter().map(|property| json!(property)).collect()
}

async fn save(app: &Application, admin: &User, item_type: &ItemType, form: Value) -> TestResponse {
    app.put(format!("/item-types/{}/properties", item_type.id))
        .acting_as(admin)
        .json(form)
        .await
}

async fn add(app: &Application, user: &User, item_type: &ItemType, sent: Value) -> TestResponse {
    app.post("/items")
        .acting_as(user)
        .json(json!({ "item_type_id": item_type.id, "values": values(item_type, sent) }))
        .await
}

#[laravel::test]
async fn the_rules_are_saved_with_the_properties_a_new_one_included(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Books", &[("title", PropertyKind::Text)]).await?;
    let mut properties = fields(&books);
    properties.push(json!({ "label": "Series", "slug": "series", "kind": "text" }));
    let rules = json!([{ "rule": "at_least_one", "properties": ["title", "series"] }]);

    save(
        &app,
        &admin,
        &books,
        json!({ "properties": properties, "validation": rules }),
    )
    .await
    .assert_redirect_to("/item-types");
    assert_eq!(stored(&books).await?, rules);
    let entry = last_activity().await?;
    assert_eq!(entry.event.as_deref(), Some("updated"));
    assert_eq!(entry.subject_type.as_deref(), Some("item_type"));
    let changed = entry.attribute_changes["attributes"].as_object().expect("what changed");
    assert_eq!(changed.keys().collect::<Vec<_>>(), ["validation"]);

    // A form that doesn't say keeps them, even when a property has another slug.
    let books = ItemType::find_with_properties(books.id).await?;
    let mut properties = fields(&books);
    properties[1]["slug"] = json!("saga");
    save(&app, &admin, &books, json!({ "properties": properties }))
        .await
        .assert_redirect();
    let renamed = json!([{ "rule": "at_least_one", "properties": ["title", "saga"] }]);
    assert_eq!(stored(&books).await?, renamed);

    save(
        &app,
        &admin,
        &books,
        json!({ "properties": properties, "validation": [] }),
    )
    .await
    .assert_redirect();
    assert_eq!(stored(&books).await?, Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_new_type_comes_with_its_rules(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let rules = json!([{ "rule": "in_order", "properties": ["least", "most"] }]);
    let form = json!({
        "singular": "Game", "plural": "Games", "gender": "masculine", "slug": "games",
        "properties": [
            { "label": "Name", "slug": "name", "kind": "text" },
            { "label": "Least", "slug": "least", "kind": "number" },
            { "label": "Most", "slug": "most", "kind": "number" },
        ],
        "header": { "subtitle_position": "below", "templates": [{ "title": [{ "property": "name" }] }] },
        "validation": rules,
    });

    for path in ["/item-types", "/entity-types"] {
        app.post(path)
            .acting_as(&admin)
            .json(&form)
            .await
            .assert_redirect_to(path);
        // Not an edit of the type that was just created.
        let events: Vec<_> = activities()
            .await?
            .into_iter()
            .filter_map(|entry| entry.event)
            .collect();
        assert!(events.iter().all(|event| event == "created"), "{events:?}");
    }
    assert_eq!(stored(&ItemType::query().first_or_fail().await?).await?, rules);
    let games = EntityType::query().first_or_fail().await?;
    assert_eq!(json!(games.validation)[0]["rule"], "in_order");

    Ok(())
}

#[laravel::test]
async fn a_rule_that_makes_no_sense_is_refused_with_the_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let mut books = books().await?;
    create!(books.properties() {
        label: "Sequel",
        slug: "sequel",
        kind: PropertyKind::Item,
        required: false,
        linked_item_types: Some(LinkedItemTypes::ALL),
        position: 5,
    })
    .await?;
    books = ItemType::find_with_properties(books.id).await?;
    let mut properties = fields(&books);
    properties[0]["label"] = json!("Name");
    let before = stored(&books).await?;

    let set = |rule: &str, properties: &[&str]| json!({ "rule": rule, "properties": properties });
    let when = |property: &str, is: &str, properties: &[&str]| {
        json!({
            "rule": "required_when", "property": property, "is": is, "properties": properties,
        })
    };
    for (rules, field, message) in [
        (
            json!([set("at_least_one", &["title"])]),
            "0.properties",
            "errors.rule_two_properties",
        ),
        (
            json!([set("at_most_one", &[])]),
            "0.properties",
            "errors.rule_two_properties",
        ),
        (
            json!([set("at_least_one", &["title", "title"])]),
            "0.properties",
            "errors.invalid",
        ),
        (
            json!([set("at_least_one", &["title", "gone"])]),
            "0.properties",
            "errors.invalid",
        ),
        (
            json!([set("at_least_one", &["title", "sequel"])]),
            "0.properties",
            "errors.invalid",
        ),
        (
            json!([set("in_order", &["volume"])]),
            "0.properties",
            "errors.rule_two_numbers",
        ),
        (
            json!([set("in_order", &["volume", "volume"])]),
            "0.properties",
            "errors.rule_two_numbers",
        ),
        (
            json!([set("in_order", &["volume", "title"])]),
            "0.properties",
            "errors.invalid",
        ),
        (
            json!([when("series", "filled", &[])]),
            "0.properties",
            "errors.rule_one_property",
        ),
        (
            json!([when("series", "filled", &["series"])]),
            "0.properties",
            "errors.invalid",
        ),
        (
            json!([when("series", "yes", &["volume"])]),
            "0.property",
            "errors.invalid",
        ),
        (
            json!([when("sequel", "empty", &["volume"])]),
            "0.property",
            "errors.invalid",
        ),
        (
            json!([set("required_when", &["volume"])]),
            "0.property",
            "errors.required",
        ),
        (json!([when("series", "maybe", &["volume"])]), "0.is", "errors.invalid"),
        (json!([set("all", &["title", "series"])]), "0.rule", "errors.invalid"),
        (
            json!([
                set("at_least_one", &["title", "series"]),
                set("at_most_one", &["title", "series"]),
                set("at_least_one", &["series", "title"]),
            ]),
            "2",
            "errors.rule_exists",
        ),
        (
            json!([
                set("in_order", &["volume", "rating"]),
                set("in_order", &["rating", "volume"]),
                set("in_order", &["volume", "rating"]),
            ]),
            "2",
            "errors.rule_exists",
        ),
    ] {
        save(
            &app,
            &admin,
            &books,
            json!({ "properties": properties, "validation": rules }),
        )
        .await
        .assert_invalid_messages(&[(&format!("validation.{field}"), message)]);
    }

    assert_eq!(stored(&books).await?, before);
    let title = ItemTypeProperty::find_or_fail(id(&books, "title")).await?;
    assert_eq!(title.label, "TITLE");

    Ok(())
}

#[laravel::test]
async fn an_item_that_breaks_a_rule_is_refused_with_all_its_errors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = books().await?;
    let field = |slug: &str| format!("values.{}", id(&books, slug));

    add(&app, &user, &books, json!({ "volume": 1.5, "read": true }))
        .await
        .assert_invalid_messages(&[
            ("rules.0", "errors.at_least_one?any=TITLE&any=SERIES"),
            (&field("volume"), "errors.whole_number"),
            (&field("rating"), "errors.required_when_yes?name=READ"),
        ]);
    add(&app, &user, &books, json!({ "series": "Dune" }))
        .await
        .assert_invalid_messages(&[(&field("volume"), "errors.required_when_filled?name=SERIES")]);
    assert_eq!(Item::query().count().await?, 0);

    add(
        &app,
        &user,
        &books,
        json!({ "series": "Dune", "volume": 0, "read": false }),
    )
    .await
    .assert_redirect_to("/");
    assert_eq!(Item::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_new_rule_applies_to_a_saved_item_at_its_next_save(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type(
        "Books",
        &[("title", PropertyKind::Text), ("series", PropertyKind::Text)],
    )
    .await?;
    add(&app, &admin, &books, json!({})).await.assert_redirect_to("/");
    let item = Item::query().first_or_fail().await?;

    let rules = json!([{ "rule": "at_least_one", "properties": ["title", "series"] }]);
    save(
        &app,
        &admin,
        &books,
        json!({ "properties": fields(&books), "validation": rules }),
    )
    .await
    .assert_redirect();
    let kept = Item::find_or_fail(item.id).await?;
    assert_eq!((kept.updated_at, kept.values), (item.updated_at, item.values));

    let edit = |sent: Value| {
        app.put(format!("/items/{}", item.id))
            .acting_as(&admin)
            .json(json!({ "values": values(&books, sent) }))
    };
    edit(json!({})).await.assert_invalid(&["rules.0"]);
    edit(json!({ "title": "Dune" })).await.assert_valid(&[]);

    Ok(())
}

#[laravel::test]
async fn an_entity_follows_the_rules_of_its_type_wherever_it_is_added(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    for (position, slug) in (0..).zip(["name", "pseudonym"]) {
        create!(authors.properties() {
            label: slug,
            slug,
            kind: PropertyKind::Text,
            required: false,
            position,
        })
        .await?;
    }
    let authors = EntityType::find_with_properties(authors.id).await?;
    let rules = json!([{ "rule": "at_least_one", "properties": ["name", "pseudonym"] }]);
    app.put(format!("/entity-types/{}/properties", authors.id))
        .acting_as(&admin)
        .json(json!({ "properties": *authors.properties, "validation": rules }))
        .await
        .assert_redirect_to("/entity-types");
    let entry = last_activity().await?;
    assert!(entry.attribute_changes["attributes"]["validation"].is_array());

    let form =
        |name: &str| json!({ "entity_type_id": authors.id, "values": { authors.properties[0].id.to_string(): name } });
    let message = "errors.at_least_one?any=name&any=pseudonym";
    app.post("/entities")
        .acting_as(&admin)
        .json(form(" "))
        .await
        .assert_invalid_messages(&[("rules.0", message)]);
    // As the form over that of an item sends it.
    app.post("/entities")
        .acting_as(&admin)
        .header("Accept", "application/json")
        .json(form(" "))
        .await
        .assert_unprocessable();
    app.post("/entities")
        .acting_as(&admin)
        .json(form("Frank"))
        .await
        .assert_valid(&[]);

    let frank = Entity::query().first_or_fail().await?;
    app.put(format!("/entities/{}", frank.id))
        .acting_as(&admin)
        .json(form(""))
        .await
        .assert_invalid_messages(&[("rules.0", message)]);

    Ok(())
}

#[laravel::test]
async fn an_edit_of_several_items_that_breaks_a_rule_changes_none(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = books().await?;
    let mut items = Vec::new();
    for sent in [json!({ "title": "Dune", "rating": 5 }), json!({ "title": "Emma" })] {
        add(&app, &user, &books, sent).await.assert_redirect_to("/");
        items.push(Item::query().order_by(Item::id.desc()).first_or_fail().await?);
    }
    let edit = |ids: &[&Item], slug: &str, action: &str, value: Value| {
        app.put("/items/bulk").acting_as(&user).json(json!({
            "ids": ids.iter().map(|item| item.id).collect::<Vec<_>>(),
            "property_id": id(&books, slug), "action": action, "value": value,
        }))
    };
    let values_of = async || -> laravel::Result<Vec<PropertyValues>> {
        let items = Item::query().order_by(Item::id).get().await?;
        Ok(items.into_iter().map(|item| item.values.0).collect())
    };
    let (before, entries) = (values_of().await?, activities().await?.len());
    let broken = |position: usize| format!("rules.{}.{position}", books.id);

    // The second has no rating.
    edit(&[&items[0], &items[1]], "read", "replace", json!(true))
        .await
        .assert_invalid_messages(&[(&broken(2), "errors.items_break_rule")]);
    edit(&[&items[0], &items[1]], "title", "empty", Value::Null)
        .await
        .assert_invalid_messages(&[(&broken(0), "errors.items_break_rule")]);
    assert_eq!(values_of().await?, before);
    assert_eq!(activities().await?.len(), entries);

    edit(&[&items[0]], "read", "replace", json!(true))
        .await
        .assert_valid(&[]);
    assert_eq!(values_of().await?[0][&id(&books, "read")], json!(true));

    Ok(())
}

#[laravel::test]
async fn a_property_deleted_or_of_another_kind_leaves_the_rules(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = with_rules(
        books().await?,
        json!([
            { "rule": "at_most_one", "properties": ["title", "series", "volume"] },
            { "rule": "at_most_one", "properties": ["title", "volume"] },
            { "rule": "at_least_one", "properties": ["title", "series"] },
            { "rule": "required_when", "property": "read", "is": "yes", "properties": ["rating", "title"] },
            { "rule": "required_when", "property": "read", "is": "filled", "properties": ["title"] },
            { "rule": "in_order", "properties": ["volume", "rating"] },
        ]),
    )
    .await?;

    // Without the series, the first rule is the same as the second.
    let mut properties = fields(&books);
    properties.remove(1);
    save(&app, &admin, &books, json!({ "properties": properties }))
        .await
        .assert_redirect();
    assert_eq!(
        stored(&books).await?,
        json!([
            { "rule": "at_most_one", "properties": ["title", "volume"] },
            { "rule": "required_when", "property": "read", "is": "yes", "properties": ["rating", "title"] },
            { "rule": "required_when", "property": "read", "is": "filled", "properties": ["title"] },
            { "rule": "in_order", "properties": ["volume", "rating"] },
        ])
    );

    let mut properties = fields(&ItemType::find_with_properties(books.id).await?);
    properties[1]["kind"] = json!("item");
    properties[1]["linked_item_types"] = json!("all");
    properties[2]["kind"] = json!("text");
    save(&app, &admin, &books, json!({ "properties": properties }))
        .await
        .assert_redirect();
    assert_eq!(
        stored(&books).await?,
        json!([{ "rule": "required_when", "property": "read", "is": "filled", "properties": ["title"] }])
    );

    Ok(())
}

#[laravel::test]
async fn the_rules_of_each_type_follow_its_shared_properties(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let shared = create!(SharedProperty {
        label: "Year",
        slug: "year",
        kind: PropertyKind::Number,
    })
    .await?;
    let mut types = Vec::new();
    for plural in ["Books", "Films"] {
        let item_type = item_type(
            plural,
            &[
                ("year", PropertyKind::Number),
                ("length", PropertyKind::Number),
                ("title", PropertyKind::Text),
            ],
        )
        .await?;
        update!(ItemTypeProperty::query().filter(ItemTypeProperty::id.eq(id(&item_type, "year"))) {
            shared_property_id: Some(shared.id),
        })
        .await?;
        let rules = json!([
            { "rule": "in_order", "properties": ["length", "year"] },
            { "rule": "at_least_one", "properties": ["year", "title"] },
        ]);
        types.push(with_rules(item_type, rules).await?);
    }
    let any = json!({ "rule": "at_least_one", "properties": ["year", "title"] });

    app.put(format!("/item-types/shared-properties/{}", shared.id))
        .acting_as(&admin)
        .json(json!({ "property": { "label": "Year", "slug": "year", "kind": "text" } }))
        .await
        .assert_redirect_to("/item-types");
    for item_type in &types {
        assert_eq!(stored(item_type).await?, json!([any]));
    }

    // No longer shared, each type has its own, under the same id.
    app.delete(format!("/item-types/shared-properties/{}/sharing", shared.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/item-types");
    for item_type in &types {
        assert_eq!(stored(item_type).await?, json!([any]));
    }

    // Shared again from one of them, then changed to a kind that no rule takes.
    let books = ItemType::find_with_properties(types[0].id).await?;
    let mut properties = fields(&books);
    properties[0]["share"] = json!(true);
    save(&app, &admin, &books, json!({ "properties": properties }))
        .await
        .assert_redirect();
    assert_eq!(stored(&books).await?, json!([any]));
    let shared = SharedProperty::query().first_or_fail().await?;
    app.put(format!("/item-types/shared-properties/{}", shared.id))
        .acting_as(&admin)
        .json(json!({
            "property": { "label": "Year", "slug": "year", "kind": "item", "linked_item_types": "all" },
        }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(stored(&types[0]).await?, Value::Null);
    assert_eq!(stored(&types[1]).await?, json!([any]));

    Ok(())
}
