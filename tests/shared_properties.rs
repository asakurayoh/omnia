//! The properties that several item types share: defining them, using them in a type, and what changes for every type
//! or for one only. The values of the items are always keyed by the property of their type.

use app::models::{
    EntityType, Header, HeaderEntry, HeaderTemplate, Item, ItemType, ItemTypeLayout, ItemTypeProperty, LinkValue,
    PropertyKind, PropertyRules, PropertyValues, SharedProperty, User,
};
use app::testing::{activities, last_activity};
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn item_type(plural: &str, position: i32) -> laravel::Result<ItemType> {
    create!(ItemType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
        position,
    })
    .await
}

async fn property(item_type: &ItemType, label: &str, kind: PropertyKind) -> laravel::Result<ItemTypeProperty> {
    let position = i32::try_from(item_type.properties().count().await?).expect("a few properties");

    create!(item_type.properties() {
        label,
        slug: label.to_lowercase(),
        kind,
        required: false,
        position,
    })
    .await
}

/// A type whose items have a Title and a Year of their own, with one item, a header and a card that show both.
async fn type_with_year(plural: &str, position: i32, year: i64) -> laravel::Result<(ItemType, ItemTypeProperty)> {
    let mut item_type = item_type(plural, position).await?;
    let title = property(&item_type, "Title", PropertyKind::Text).await?;
    let own_year = property(&item_type, "Year", PropertyKind::Number).await?;
    let entry = |property: Ulid| HeaderEntry {
        property,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
        fields: Vec::new(),
    };
    update!(item_type {
        header: Header {
            templates: vec![HeaderTemplate {
                title: vec![entry(title.id)],
                subtitle: vec![entry(own_year.id)],
            }],
            ..Header::default()
        },
        layout: Some(ItemTypeLayout {
            left: vec![own_year.id],
            ..ItemTypeLayout::default()
        }),
    })
    .await?;
    create!(Item::factory() {
        item_type_id: item_type.id,
        values: PropertyValues::from([(title.id, json!("Dune")), (own_year.id, json!(year))]),
    })
    .await?;

    Ok((item_type, own_year))
}

/// Books, Records and Films, whose Year is the same shared property.
async fn sharing_year() -> laravel::Result<(SharedProperty, Vec<ItemType>)> {
    let shared = create!(SharedProperty {
        label: "Year",
        slug: "year",
        kind: PropertyKind::Number,
    })
    .await?;
    let mut item_types = Vec::new();
    for (position, (plural, year)) in (0..).zip([("Books", 1965), ("Records", 1959), ("Films", 1999)]) {
        let (item_type, mut year) = type_with_year(plural, position, year).await?;
        update!(year {
            shared_property_id: Some(shared.id)
        })
        .await?;
        item_types.push(item_type);
    }

    Ok((shared, item_types))
}

async fn properties(item_type: &ItemType) -> laravel::Result<Vec<ItemTypeProperty>> {
    item_type.properties().order_by(ItemTypeProperty::position).get().await
}

/// The properties of a type as its form sends them: only whether it's required for a shared one.
async fn fields(item_type: &ItemType) -> laravel::Result<Vec<Value>> {
    Ok(properties(item_type)
        .await?
        .into_iter()
        .map(|property| match property.shared_property_id {
            Some(shared) => {
                json!({ "id": property.id, "shared_property_id": shared, "required": property.required })
            }
            None => serde_json::to_value(property).expect("a property serializes"),
        })
        .collect())
}

fn year(changes: Value) -> Value {
    let mut property = json!({ "label": "Year", "slug": "year", "kind": "number" });
    for (key, value) in changes.as_object().expect("the changes are an object") {
        property[key] = value.clone();
    }

    json!({ "property": property })
}

fn path(shared: &SharedProperty) -> String {
    format!("/item-types/shared-properties/{}", shared.id)
}

/// What sharing never changes: the values of every item, and the header and the layout of every type.
async fn stored() -> laravel::Result<Value> {
    let items = Item::query().order_by(Item::id).get().await?;
    let item_types = ItemType::query().order_by(ItemType::id).get().await?;

    Ok(json!({
        "values": items.iter().map(|item| &item.values).collect::<Vec<_>>(),
        "headers": item_types.iter().map(|item_type| (&item_type.header, &item_type.layout)).collect::<Vec<_>>(),
    }))
}

#[laravel::test]
async fn only_those_who_manage_item_types_manage_shared_properties(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (shared, _) = sharing_year().await?;

    app.post("/item-types/shared-properties")
        .acting_as(&user)
        .json(year(json!({})))
        .await
        .assert_forbidden();
    app.put(path(&shared))
        .acting_as(&user)
        .json(year(json!({ "label": "Released" })))
        .await
        .assert_forbidden();
    app.delete(path(&shared)).acting_as(&user).await.assert_forbidden();
    app.delete(format!("{}/sharing", path(&shared)))
        .acting_as(&user)
        .await
        .assert_forbidden();

    assert_eq!(SharedProperty::find_or_fail(shared.id).await?.label, "Year");

    Ok(())
}

#[laravel::test]
async fn a_shared_property_is_created_then_used_by_several_types(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    app.post("/item-types/shared-properties")
        .acting_as(&admin)
        .json(year(json!({ "rules": { "min": 1450, "max": 2100 } })))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("ItemTypes/Index")
        .has_count("sharedProperties", 1)
        .equals("sharedProperties.0.label", "Year")
        .flash("toast.message", "shared_properties.saved");
    let shared = SharedProperty::query().first_or_fail().await?;
    let entry = last_activity().await?;
    assert_eq!(entry.subject_type.as_deref(), Some("shared_property"));
    assert_eq!(entry.event.as_deref(), Some("created"));
    assert_eq!(entry.properties["name"], "Year");

    for (position, plural) in (0..).zip(["Books", "Films"]) {
        let item_type = item_type(plural, position).await?;
        property(&item_type, "Title", PropertyKind::Text).await?;
        let mut sent = fields(&item_type).await?;
        sent.push(json!({ "shared_property_id": shared.id, "required": plural == "Films" }));
        app.put(format!("/item-types/{}/properties", item_type.id))
            .acting_as(&admin)
            .json(json!({ "properties": sent }))
            .await
            .assert_redirect_to("/item-types");

        let saved = &properties(&item_type).await?[1];
        assert_eq!(saved.shared_property_id, Some(shared.id));
        assert_eq!((saved.label.as_str(), saved.slug.as_str()), ("Year", "year"));
        assert_eq!(saved.kind, PropertyKind::Number);
        assert_eq!(saved.rules, shared.rules);
        assert_eq!(saved.required, plural == "Films");
        let entry = last_activity().await?;
        assert_eq!(entry.subject_type.as_deref(), Some("item_type"));
        assert_eq!(entry.subject_id.map(String::from), Some(item_type.id.to_string()));
        assert_eq!(entry.event.as_deref(), Some("shared_property_added"));
        assert_eq!(entry.properties["name"], "Year");
        assert_eq!(entry.properties["item_type_id"], json!(item_type.id));
    }

    Ok(())
}

#[laravel::test]
async fn the_wizard_creates_a_type_with_a_shared_property(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (shared, _) = sharing_year().await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(json!({
            "singular": "Game",
            "plural": "Games",
            "gender": "masculine",
            "slug": "games",
            "properties": [
                { "label": "Title", "slug": "title", "kind": "text", "share": true },
                { "shared_property_id": shared.id },
            ],
            "header": {
                "subtitle_position": "below",
                "templates": [{ "title": [{ "property": "title" }], "subtitle": [{ "property": "year" }] }],
            },
            "layout": { "left": ["year"] },
        }))
        .await
        .assert_redirect_to("/item-types");

    let games = ItemType::query()
        .filter(ItemType::slug.eq("games"))
        .first_or_fail()
        .await?;
    let [title, year] = properties(&games).await?.try_into().expect("two properties");
    assert_eq!(year.shared_property_id, Some(shared.id));
    assert_eq!(games.header.templates[0].subtitle[0].property, year.id);
    assert_eq!(games.layout.expect("a layout").left, [year.id]);
    let new = SharedProperty::find_or_fail(title.shared_property_id.expect("a shared title")).await?;
    assert_eq!(new.label, "Title");

    Ok(())
}

#[laravel::test]
async fn a_property_that_is_not_shared_needs_everything(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let games = item_type("Games", 3).await?;
    let (shared, _) = sharing_year().await?;

    app.put(format!("/item-types/{}/properties", games.id))
        .acting_as(&admin)
        .json(json!({ "properties": [{ "required": true }] }))
        .await
        .assert_invalid(&["properties.0.label", "properties.0.slug", "properties.0.kind"]);
    // The shared part itself can't leave it out either.
    app.put(path(&shared))
        .acting_as(&admin)
        .json(json!({ "property": { "shared_property_id": shared.id } }))
        .await
        .assert_invalid(&["property.shared_property_id"]);
    app.post("/item-types/shared-properties")
        .acting_as(&admin)
        .json(year(json!({ "rules": { "min": 9, "max": 1 } })))
        .await
        .assert_invalid_messages(&[("property.rules.min", "errors.min_above_max")]);
    app.post("/item-types/shared-properties")
        .acting_as(&admin)
        .json(year(json!({ "kind": "entity" })))
        .await
        .assert_invalid_messages(&[("property.entity_type_id", "errors.required")]);

    assert_eq!(SharedProperty::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_change_applies_to_every_type_that_uses_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (shared, item_types) = sharing_year().await?;
    let mut films_year = properties(&item_types[2]).await?.remove(1);
    update!(films_year { required: true }).await?;
    let before = stored().await?;
    let entries = activities().await?.len();

    app.put(path(&shared))
        .acting_as(&admin)
        .json(year(
            json!({ "label": "Released", "slug": "released", "rules": { "min": 1450 }, "required": true }),
        ))
        .await
        .assert_redirect_to("/item-types");

    for item_type in &item_types {
        let property = &properties(item_type).await?[1];
        assert_eq!(
            (property.label.as_str(), property.slug.as_str()),
            ("Released", "released")
        );
        assert_eq!(property.rules.as_ref().and_then(|rules| rules.min), Some(1450));
        // Each type keeps its own.
        assert_eq!(property.required, item_type.id == item_types[2].id);
    }
    assert_eq!(stored().await?, before);

    // Once, on the shared property.
    assert_eq!(activities().await?.len(), entries + 1);
    let entry = last_activity().await?;
    assert_eq!(entry.subject_type.as_deref(), Some("shared_property"));
    assert_eq!(entry.event.as_deref(), Some("updated"));
    assert_eq!(entry.attribute_changes["old"]["label"], "Year");
    assert_eq!(entry.attribute_changes["attributes"]["label"], "Released");

    Ok(())
}

#[laravel::test]
async fn the_form_of_a_type_changes_only_what_is_its_own(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (shared, item_types) = sharing_year().await?;
    let books = &item_types[0];
    let [title, own_year] = properties(books).await?.try_into().expect("two properties");

    // As a form opened before the property was shared, or changed since, sends it.
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [
            { "id": own_year.id, "label": "Old", "slug": "old", "kind": "text", "required": true },
            title,
        ] }))
        .await
        .assert_redirect_to("/item-types");

    let [saved, _] = properties(books).await?.try_into().expect("two properties");
    assert_eq!(saved.id, own_year.id);
    assert_eq!(saved.shared_property_id, Some(shared.id));
    assert_eq!((saved.label.as_str(), saved.kind), ("Year", PropertyKind::Number));
    assert!(saved.required);
    for other in &item_types[1..] {
        let year = &properties(other).await?[1];
        assert_eq!((year.slug.as_str(), year.required), ("year", false));
    }

    Ok(())
}

#[laravel::test]
async fn an_existing_property_becomes_shared_without_changing_anything_else(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (books, own_year) = type_with_year("Books", 0, 1965).await?;
    let (films, films_year) = type_with_year("Films", 1, 1999).await?;
    let before = stored().await?;

    let mut sent = fields(&books).await?;
    sent[1]["share"] = json!(true);
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": sent }))
        .await
        .assert_redirect_to("/item-types");

    let shared = SharedProperty::query().first_or_fail().await?;
    assert_eq!((shared.label.as_str(), shared.slug.as_str()), ("Year", "year"));
    let saved = &properties(&books).await?[1];
    assert_eq!((saved.id, saved.shared_property_id), (own_year.id, Some(shared.id)));
    assert_eq!(stored().await?, before);
    // The Year of films has the same label and stays its own.
    let other = &properties(&films).await?[1];
    assert_eq!((other.id, other.shared_property_id), (films_year.id, None));

    let entries = activities().await?;
    let [created, updated] = entries.last_chunk().expect("two entries");
    assert_eq!(created.subject_type.as_deref(), Some("shared_property"));
    assert_eq!(updated.subject_type.as_deref(), Some("item_type_property"));
    assert_eq!(
        updated.attribute_changes["attributes"],
        json!({ "shared_property_id": shared.id })
    );

    Ok(())
}

#[laravel::test]
async fn a_slug_taken_in_a_type_is_refused_with_its_name(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (shared, item_types) = sharing_year().await?;
    for item_type in &item_types[1..] {
        property(item_type, "Released", PropertyKind::Text).await?;
    }

    app.put(path(&shared))
        .acting_as(&admin)
        .json(year(json!({ "slug": "released" })))
        .await
        .assert_invalid_messages(&[("property.slug", "errors.slug_taken_in?names=Records%2C+Films")]);

    // Adding it to a type, and sharing a property under a slug that another one has.
    let (games, _) = type_with_year("Games", 3, 2011).await?;
    for change in [
        json!({ "shared_property_id": shared.id }),
        json!({ "label": "Year", "slug": "year", "kind": "text", "share": true }),
    ] {
        let mut sent = fields(&games).await?;
        sent.push(change);
        app.put(format!("/item-types/{}/properties", games.id))
            .acting_as(&admin)
            .json(json!({ "properties": sent }))
            .await
            .assert_invalid_messages(&[("properties.2.slug", "errors.slug_taken_in?names=Games")]);
    }

    assert_eq!(properties(&item_types[0]).await?[1].slug, "year");
    assert_eq!(properties(&games).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn the_items_of_any_type_refuse_another_kind(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (shared, item_types) = sharing_year().await?;
    let change = || {
        app.put(path(&shared))
            .acting_as(&admin)
            .json(year(json!({ "kind": "text" })))
    };

    change().await.assert_invalid_messages(&[(
        "property.kind",
        "errors.shared_property_in_use?names=Books%2C+Records%2C+Films",
    )]);
    for item_type in &item_types[..2] {
        item_type.items().delete().await?;
    }
    change()
        .await
        .assert_invalid_messages(&[("property.kind", "errors.shared_property_in_use?names=Films")]);
    assert_eq!(properties(&item_types[0]).await?[1].kind, PropertyKind::Number);

    item_types[2].items().delete().await?;
    change().await.assert_redirect_to("/item-types");
    for item_type in &item_types {
        assert_eq!(properties(item_type).await?[1].kind, PropertyKind::Text);
    }

    Ok(())
}

#[laravel::test]
async fn a_kind_that_fits_no_header_leaves_those_of_every_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (shared, item_types) = sharing_year().await?;
    Item::query().delete().await?;
    let change = || {
        app.put(path(&shared))
            .acting_as(&admin)
            .json(year(json!({ "kind": "boolean" })))
    };

    let mut records = ItemType::find_or_fail(item_types[1].id).await?;
    let header = records.header.clone();
    let mut titled_by_year = header.clone();
    titled_by_year.templates[0].title = titled_by_year.templates[0].subtitle.split_off(0);
    update!(records { header: titled_by_year }).await?;
    change()
        .await
        .assert_invalid_messages(&[("property.kind", "errors.shared_property_is_title?names=Records")]);

    update!(records { header }).await?;
    let entries = activities().await?.len();
    change().await.assert_redirect_to("/item-types");
    // The shared property's, and that of the header of each type.
    assert_eq!(activities().await?.len(), entries + 1 + item_types.len());
    for item_type in &item_types {
        let saved = ItemType::find_or_fail(item_type.id).await?;
        assert!(saved.header.templates[0].subtitle.is_empty());
        assert_eq!(saved.layout, item_type.layout);
    }

    Ok(())
}

#[laravel::test]
async fn deleting_the_values_of_entities_counts_the_items_of_every_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let actors = EntityType::factory().create().await?;
    let role = LinkValue {
        label: Some("Role".into()),
        kind: PropertyKind::Text,
        entity_type_id: None,
        required: false,
        rules: None,
    };
    let shared = create!(SharedProperty {
        label: "Actors",
        slug: "actors",
        kind: PropertyKind::Entity,
        entity_type_id: Some(actors.id),
        multiple: true,
        link_value: Some(role.clone()),
    })
    .await?;
    let actor = laravel::str::ulid();
    for plural in ["Films", "Plays"] {
        let property = create!(item_type(plural, 0).await?.properties() {
            shared_property_id: Some(shared.id),
            label: "Actors",
            slug: "actors",
            kind: PropertyKind::Entity,
            required: false,
            entity_type_id: Some(actors.id),
            multiple: true,
            link_value: Some(role.clone()),
            position: 0,
        })
        .await?;
        create!(Item::factory() {
            item_type_id: property.item_type_id,
            values: PropertyValues::from([(property.id, json!([{ "entity": actor, "value": "Neo" }, { "entity": laravel::str::ulid() }]))]),
        })
        .await?;
    }
    let save = |changes: Value, delete_values: u64| {
        let mut body = json!({ "property": {
            "label": "Actors", "slug": "actors", "kind": "entity", "entity_type_id": actors.id, "multiple": true,
        } });
        for (key, value) in changes.as_object().expect("the changes are an object") {
            body["property"][key] = value.clone();
        }
        body["delete_values"] = json!(delete_values);

        app.put(path(&shared)).acting_as(&admin).json(body)
    };

    save(json!({ "multiple": false }), 2).await.assert_invalid_messages(&[(
        "property.multiple",
        "errors.shared_property_has_several?names=Films%2C+Plays",
    )]);
    let others = EntityType::factory().create().await?;
    save(json!({ "entity_type_id": others.id }), 2)
        .await
        .assert_invalid_messages(&[(
            "property.entity_type_id",
            "errors.shared_property_in_use?names=Films%2C+Plays",
        )]);
    for too_few in [0, 1] {
        save(json!({}), too_few)
            .await
            .assert_invalid_messages(&[("link_values", "2")]);
    }
    for item in Item::query().get().await? {
        let rows = item.values.values().next().expect("the actors");
        assert_eq!(rows[0]["value"], "Neo");
    }

    // More than there are: some values went since.
    save(json!({}), 3).await.assert_redirect_to("/item-types");

    for item in Item::query().get().await? {
        let rows = item.values.values().next().expect("the actors");
        assert_eq!(rows[0], json!(actor));
    }
    let entry = last_activity().await?;
    assert_eq!(entry.subject_type.as_deref(), Some("shared_property"));
    assert_eq!(entry.properties["values_deleted"], 2);

    Ok(())
}

#[laravel::test]
async fn removing_it_from_a_type_leaves_it_in_the_others(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (shared, item_types) = sharing_year().await?;
    let books = &item_types[0];
    let only_title = json!({ "properties": [fields(books).await?.remove(0)] });
    let save = || {
        app.put(format!("/item-types/{}/properties", books.id))
            .acting_as(&admin)
            .json(only_title.clone())
    };

    // Like any property that items use.
    save()
        .await
        .assert_invalid_messages(&[("properties", "errors.property_in_use")]);
    books.items().delete().await?;
    save().await.assert_redirect_to("/item-types");

    assert_eq!(properties(books).await?.len(), 1);
    assert_eq!(shared.properties().count().await?, 2);
    let removed = activities()
        .await?
        .into_iter()
        .find(|entry| entry.event.as_deref() == Some("shared_property_removed"))
        .expect("the removal");
    assert_eq!(removed.subject_type.as_deref(), Some("item_type"));
    assert_eq!(removed.properties["name"], "Year");

    Ok(())
}

#[laravel::test]
async fn only_an_unused_shared_property_is_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (shared, item_types) = sharing_year().await?;

    app.delete(path(&shared))
        .acting_as(&admin)
        .await
        .assert_invalid_messages(&[(
            "shared_property",
            "errors.shared_property_used?names=Books%2C+Records%2C+Films",
        )]);

    for item_type in item_types {
        app.delete(format!("/item-types/{}", item_type.id))
            .acting_as(&admin)
            .await
            .assert_redirect_to("/item-types");
    }
    app.assert_model_exists(&shared).await;
    app.delete(path(&shared))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/item-types");
    app.assert_model_missing(&shared).await;
    let entry = last_activity().await?;
    assert_eq!(entry.subject_type.as_deref(), Some("shared_property"));
    assert_eq!(entry.event.as_deref(), Some("deleted"));

    Ok(())
}

#[laravel::test]
async fn stopping_the_sharing_gives_each_type_its_own(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (mut shared, item_types) = sharing_year().await?;
    let rules = PropertyRules {
        min: Some(1450),
        ..PropertyRules::default()
    };
    app.put(path(&shared))
        .acting_as(&admin)
        .json(year(json!({ "rules": rules })))
        .await
        .assert_redirect_to("/item-types");
    shared = SharedProperty::find_or_fail(shared.id).await?;
    let before = stored().await?;
    let mut ids = Vec::new();
    for item_type in &item_types {
        ids.push(properties(item_type).await?[1].id);
    }
    let entries = activities().await?.len();

    app.delete(format!("{}/sharing", path(&shared)))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/item-types");

    app.assert_model_missing(&shared).await;
    assert_eq!(stored().await?, before);
    for (item_type, id) in item_types.iter().zip(ids) {
        let own = &properties(item_type).await?[1];
        assert_eq!((own.id, own.shared_property_id), (id, None));
        assert_eq!((own.label.as_str(), own.slug.as_str()), ("Year", "year"));
        assert_eq!(own.rules, Some(rules.clone()));
    }
    assert_eq!(activities().await?.len(), entries + 1);
    let entry = last_activity().await?;
    assert_eq!(entry.event.as_deref(), Some("unshared"));
    assert_eq!(entry.subject_type.as_deref(), Some("shared_property"));
    assert_eq!(entry.properties["item_types"], json!(["Books", "Records", "Films"]));

    // From then on, each is on its own.
    let books = &item_types[0];
    let mut sent = fields(books).await?;
    sent[1]["label"] = json!("Published");
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": sent }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(properties(books).await?[1].label, "Published");
    assert_eq!(properties(&item_types[1]).await?[1].label, "Year");

    // Nor can the shared property that is gone be used again.
    let gone = json!({ "shared_property_id": shared.id });
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [sent[0], sent[1], gone] }))
        .await
        .assert_invalid_messages(&[("properties.2.shared_property_id", "errors.property_not_shared")]);
    // A form opened while it was shared knows nothing of what it is now.
    let stale = json!({ "id": sent[1]["id"], "shared_property_id": shared.id, "required": true });
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [sent[0], stale] }))
        .await
        .assert_invalid_messages(&[("properties.1.shared_property_id", "errors.property_not_shared")]);

    Ok(())
}

#[laravel::test]
async fn entity_types_share_nothing_and_stay_while_a_shared_property_links_to_them(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = EntityType::factory().create().await?;
    app.post("/item-types/shared-properties")
        .acting_as(&admin)
        .json(year(json!({ "kind": "entity", "entity_type_id": authors.id })))
        .await
        .assert_redirect_to("/item-types");

    app.delete(format!("/entity-types/{}", authors.id))
        .acting_as(&admin)
        .await
        .assert_invalid_messages(&[("entity_type", "errors.entity_type_in_shared_property")]);

    let shared = SharedProperty::query().first_or_fail().await?;
    for change in [
        json!({ "shared_property_id": shared.id }),
        json!({ "label": "Name", "slug": "name", "kind": "text", "share": true }),
    ] {
        app.put(format!("/entity-types/{}/properties", authors.id))
            .acting_as(&admin)
            .json(json!({ "properties": [change] }))
            .await
            .assert_invalid_messages(&[("properties.0.shared_property_id", "errors.invalid")]);
    }

    Ok(())
}
