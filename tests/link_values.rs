//! The value that a property associates with each of its entities, like the role of each actor in a film: defining it,
//! saving items with it, and what deleting it does to the items of every user.

use app::models::{
    Entity, EntityType, Item, ItemType, ItemTypeProperty, LinkValue, PropertyKind, PropertyValues, User,
};
use app::testing::{activities, last_activity};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

async fn entity_type(plural: &str) -> laravel::Result<EntityType> {
    create!(EntityType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
    })
    .await
}

async fn entity(entity_type: &EntityType, title: &str) -> laravel::Result<Entity> {
    create!(Entity::factory() {
        entity_type_id: entity_type.id,
        title: Some(title.to_owned()),
    })
    .await
}

fn link_value(kind: PropertyKind) -> LinkValue {
    LinkValue {
        label: Some("Role".into()),
        kind,
        entity_type_id: None,
        required: false,
        rules: None,
    }
}

/// Films, whose only property, Actors, links to several entities and associates `link_value` with each.
async fn films(actors: &EntityType, link_value: Option<LinkValue>) -> laravel::Result<(ItemType, ItemTypeProperty)> {
    let films = create!(ItemType::factory() {
        singular: "Film",
        plural: "Films",
        slug: "films",
    })
    .await?;
    let property = create!(films.properties() {
        label: "Actors",
        slug: "actors",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(actors.id),
        multiple: true,
        link_value,
        position: 0,
    })
    .await?;

    Ok((films, property))
}

async fn film(user: &User, property: &ItemTypeProperty, rows: Value) -> laravel::Result<Item> {
    create!(Item::factory() {
        user_id: user.id,
        item_type_id: property.item_type_id,
        values: PropertyValues::from([(property.id, rows)]),
    })
    .await
}

async fn rows(item: &Item, property: &ItemTypeProperty) -> laravel::Result<Value> {
    Ok(Item::find_or_fail(item.id).await?.values[&property.id].clone())
}

/// `delete_values` when `count` items may lose the values of the property.
fn accepting(property: &ItemTypeProperty, count: u64) -> Value {
    json!([{ "property": property.id, "count": count }])
}

/// The Actors property as the Properties dialog sends it, with `changes`.
fn fields(property: &ItemTypeProperty, changes: Value) -> Value {
    let mut fields = serde_json::to_value(property).expect("a property serializes");
    for (key, value) in changes.as_object().expect("the changes are an object") {
        fields[key] = value.clone();
    }

    fields
}

#[laravel::test]
async fn a_property_associates_a_value_with_each_entity(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let actors = entity_type("Actors").await?;
    let characters = entity_type("Characters").await?;
    let (films, property) = films(&actors, None).await?;
    let save = |changes: Value| {
        app.put(format!("/item-types/{}/properties", films.id))
            .acting_as(&admin)
            .json(json!({ "properties": [fields(&property, changes)] }))
    };

    let role = json!({ "label": "Role", "kind": "text", "entity_type_id": characters.id, "required": true });
    save(json!({ "link_value": role }))
        .await
        .assert_redirect_to("/item-types");
    // The entity type is only for a value that is an entity.
    let saved = json!({ "label": "Role", "kind": "text", "entity_type_id": null, "required": true });
    let stored = ItemTypeProperty::find_or_fail(property.id).await?.link_value;
    assert_eq!(json!(stored), saved);
    let entry = last_activity().await?;
    assert_eq!(entry.attribute_changes["old"]["link_value"], Value::Null);
    assert_eq!(entry.attribute_changes["attributes"]["link_value"], saved);

    for (link_value, field, error) in [
        (json!({ "kind": "text" }), "label", "errors.required"),
        (json!({ "label": " ", "kind": "text" }), "label", "errors.required"),
        (
            json!({ "label": "a".repeat(256), "kind": "text" }),
            "label",
            "errors.too_long",
        ),
        (
            json!({ "label": "Role", "kind": "long_text" }),
            "kind",
            "errors.invalid",
        ),
        (json!({ "label": "Role", "kind": "url" }), "kind", "errors.invalid"),
        (
            json!({ "label": "Role", "kind": "entity" }),
            "entity_type_id",
            "errors.required",
        ),
        (
            json!({ "label": "Role", "kind": "entity", "entity_type_id": films.id }),
            "entity_type_id",
            "errors.invalid",
        ),
    ] {
        save(json!({ "link_value": link_value }))
            .await
            .assert_invalid_messages(&[(&format!("properties.0.link_value.{field}"), error)]);
    }

    // Ignored where it doesn't apply, even when it's invalid.
    for changes in [
        json!({ "multiple": false, "link_value": { "kind": "text" } }),
        json!({ "kind": "text", "link_value": { "kind": "entity" } }),
    ] {
        save(changes).await.assert_redirect_to("/item-types");
        assert!(ItemTypeProperty::find_or_fail(property.id).await?.link_value.is_none());
    }

    Ok(())
}

#[laravel::test]
async fn an_entity_type_used_only_as_a_value_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let actors = entity_type("Actors").await?;
    let characters = entity_type("Characters").await?;
    let role = LinkValue {
        entity_type_id: Some(characters.id),
        ..link_value(PropertyKind::Entity)
    };
    let (_, mut property) = films(&actors, Some(role)).await?;
    let path = format!("/entity-types/{}", characters.id);

    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(&format!("linkedItemTypes.{}", characters.id), json!(["Films"]));
    app.delete(&path)
        .acting_as(&admin)
        .header("Accept", "application/json")
        .await
        .assert_invalid_messages(&[("entity_type", "errors.entity_type_in_use")]);

    update!(property { link_value: None }).await?;
    app.delete(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entity-types");

    Ok(())
}

#[laravel::test]
async fn an_item_keeps_every_row_with_its_value(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let actors = entity_type("Actors").await?;
    let (films, property) = films(&actors, Some(link_value(PropertyKind::Text))).await?;
    let keanu = entity(&actors, "Keanu Reeves").await?;
    let laurence = entity(&actors, "Laurence Fishburne").await?;
    // Two rows of the same entity, identical ones, and rows without a value, plain ids included.
    let values = json!({ property.id.to_string(): [
        { "entity": keanu.id, "value": " Neo " },
        { "entity": laurence.id, "value": "Morpheus" },
        { "entity": keanu.id, "value": "Thomas Anderson" },
        { "entity": laurence.id, "value": "Morpheus" },
        { "entity": keanu.id, "value": "  " },
        { "entity": laurence.id, "value": null },
        keanu.id,
    ] });
    let expected = json!([
        { "entity": keanu.id, "value": "Neo" },
        { "entity": laurence.id, "value": "Morpheus" },
        { "entity": keanu.id, "value": "Thomas Anderson" },
        { "entity": laurence.id, "value": "Morpheus" },
        { "entity": keanu.id },
        { "entity": laurence.id },
        { "entity": keanu.id },
    ]);

    app.post("/items")
        .acting_as(&user)
        .json(json!({ "item_type_id": films.id, "values": values }))
        .await
        .assert_redirect_to("/");
    // A form with an image sends its values as text, and saves the same.
    app.post("/items")
        .acting_as(&user)
        .form([("item_type_id", films.id.to_string()), ("values", values.to_string())])
        .attach("image", Attachment::fake_image("cover.png", 300, 300))
        .await
        .assert_redirect_to("/");
    let saved = Item::query().get().await?;
    assert_eq!(saved.len(), 2);
    for item in saved {
        assert_eq!(item.values[&property.id], expected);
    }

    Ok(())
}

#[laravel::test]
async fn each_row_is_refused_on_its_own(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let actors = entity_type("Actors").await?;
    let characters = entity_type("Characters").await?;
    let (films, mut property) = films(&actors, None).await?;
    let keanu = entity(&actors, "Keanu Reeves").await?;
    let neo = entity(&characters, "Neo").await?;
    let id = property.id;
    let add = |rows: Value| {
        app.post("/items")
            .acting_as(&user)
            .json(json!({ "item_type_id": films.id, "values": { id.to_string(): rows } }))
    };
    let of = |value: Value| json!({ "entity": keanu.id, "value": value });

    let characters_only = LinkValue {
        entity_type_id: Some(characters.id),
        ..link_value(PropertyKind::Entity)
    };
    for (link_value, valid, refused, error) in [
        (
            link_value(PropertyKind::Text),
            json!("Neo"),
            json!("a".repeat(256)),
            "errors.too_long",
        ),
        (
            link_value(PropertyKind::Text),
            json!("Neo"),
            json!(12),
            "errors.invalid",
        ),
        (
            link_value(PropertyKind::Number),
            json!(-3),
            json!(1.5),
            "errors.whole_number",
        ),
        (
            link_value(PropertyKind::Boolean),
            json!(false),
            json!("yes"),
            "errors.invalid",
        ),
        (characters_only, json!(neo.id), json!(keanu.id), "errors.invalid"),
    ] {
        update!(property {
            link_value: Some(link_value)
        })
        .await?;
        add(json!([
            of(valid.clone()),
            of(refused.clone()),
            of(valid.clone()),
            of(refused)
        ]))
        .await
        .assert_invalid_messages(&[(&format!("values.{id}.1"), error), (&format!("values.{id}.3"), error)]);
        add(json!([of(valid)])).await.assert_redirect_to("/");
    }

    let required = LinkValue {
        required: true,
        ..link_value(PropertyKind::Text)
    };
    update!(property {
        link_value: Some(required)
    })
    .await?;
    add(json!([of(json!("Neo")), of(json!(" ")), keanu.id]))
        .await
        .assert_invalid_messages(&[
            (&format!("values.{id}.1"), "errors.required"),
            (&format!("values.{id}.2"), "errors.required"),
        ]);
    // A row with something else than an entity and a value.
    add(json!([{ "entity": keanu.id, "value": "Neo", "note": "" }, { "value": "Neo" }]))
        .await
        .assert_invalid_messages(&[
            (&format!("values.{id}.0"), "errors.invalid"),
            (&format!("values.{id}.1"), "errors.invalid"),
        ]);

    Ok(())
}

#[laravel::test]
async fn items_saved_before_the_value_keep_their_entities(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let actors = entity_type("Actors").await?;
    let (films, property) = films(&actors, None).await?;
    let keanu = entity(&actors, "Keanu Reeves").await?;
    let matrix = film(&admin, &property, json!([keanu.id])).await?;

    app.put(format!("/item-types/{}/properties", films.id))
        .acting_as(&admin)
        .json(json!({ "properties": [fields(&property, json!({ "link_value": link_value(PropertyKind::Text) }))] }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(rows(&matrix, &property).await?, json!([keanu.id]));
    app.get("/").acting_as(&admin).await.assert_inertia().equals(
        "linkedEntities",
        json!({ keanu.id.to_string(): { "title": "Keanu Reeves", "values": {} } }),
    );

    // Saved again as it was, it's no change for the log.
    let entries = Activity::query().count().await?;
    let save = |row: Value| {
        app.put(format!("/items/{}", matrix.id))
            .acting_as(&admin)
            .json(json!({ "values": { property.id.to_string(): [row] } }))
    };
    save(json!({ "entity": keanu.id })).await.assert_redirect_to("/");
    assert_eq!(Activity::query().count().await?, entries);

    save(json!({ "entity": keanu.id, "value": "Neo" }))
        .await
        .assert_redirect_to("/");
    let entry = last_activity().await?;
    let field = property.id.to_string();
    assert_eq!(
        entry.attribute_changes["attributes"]["values"][&field],
        json!([{ "entity": keanu.id, "value": "Neo" }])
    );
    assert_eq!(
        entry.properties["link_values"],
        json!({ &field: { "label": "Role", "kind": "text" } })
    );

    Ok(())
}

#[laravel::test]
async fn an_entity_used_only_as_a_value_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let actors = entity_type("Actors").await?;
    let characters = entity_type("Characters").await?;
    let role = LinkValue {
        entity_type_id: Some(characters.id),
        ..link_value(PropertyKind::Entity)
    };
    let (_, mut property) = films(&actors, Some(role)).await?;
    let keanu = entity(&actors, "Keanu Reeves").await?;
    let neo = entity(&characters, "Neo").await?;
    let matrix = film(
        &admin,
        &property,
        json!([{ "entity": keanu.id, "value": neo.id }, { "entity": keanu.id }]),
    )
    .await?;

    for (entity, slug) in [(&keanu, "actors"), (&neo, "characters")] {
        app.get(format!("/entities/{slug}"))
            .acting_as(&admin)
            .await
            .assert_inertia()
            .equals("itemCounts", json!({ entity.id.to_string(): 1 }));
        app.delete(format!("/entities/{}", entity.id))
            .acting_as(&admin)
            .header("Accept", "application/json")
            .await
            .assert_invalid_messages(&[("entity", "errors.entity_in_use")]);
    }
    app.get("/").acting_as(&admin).await.assert_inertia().equals(
        "linkedEntities",
        json!({
            keanu.id.to_string(): { "title": "Keanu Reeves", "values": {} },
            neo.id.to_string(): { "title": "Neo", "values": {} },
        }),
    );

    // A text that reads like the id of an entity isn't one.
    update!(property {
        link_value: Some(link_value(PropertyKind::Text))
    })
    .await?;
    app.get("/").acting_as(&admin).await.assert_inertia().equals(
        "linkedEntities",
        json!({ keanu.id.to_string(): { "title": "Keanu Reeves", "values": {} } }),
    );
    app.delete(format!("/entities/{}", neo.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    matrix.delete().await?;
    app.delete(format!("/entities/{}", keanu.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_users_own_items_are_counted_once_whatever_the_shape_of_their_links(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let people = entity_type("People").await?;
    let inspiration = LinkValue {
        entity_type_id: Some(people.id),
        ..link_value(PropertyKind::Entity)
    };
    let (films, actors) = films(&people, Some(inspiration)).await?;
    let director = create!(films.properties() {
        label: "Director",
        slug: "director",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(people.id),
        multiple: false,
        position: 1,
    })
    .await?;
    let keanu = entity(&people, "Keanu Reeves").await?;
    let carrie = entity(&people, "Carrie-Anne Moss").await?;

    let mut expected = Vec::new();
    for rows in [
        json!([keanu.id]),
        json!([{ "entity": keanu.id }]),
        json!([{ "entity": keanu.id, "value": carrie.id }]),
        json!([{ "entity": carrie.id, "value": keanu.id }]),
        json!([{ "entity": keanu.id, "value": keanu.id }, { "entity": keanu.id }]),
    ] {
        expected.push(film(&user, &actors, rows).await?.id.to_string());
    }
    let twice = create!(Item::factory() {
        user_id: user.id,
        item_type_id: films.id,
        values: PropertyValues::from([(actors.id, json!([keanu.id])), (director.id, json!([keanu.id]))]),
    })
    .await?;
    expected.push(twice.id.to_string());
    film(&user, &actors, json!([carrie.id])).await?;
    film(&other, &actors, json!([keanu.id])).await?;

    app.get("/entities/people")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals(
            "ownItemCounts",
            json!({ keanu.id.to_string(): 6, carrie.id.to_string(): 3 }),
        );
    expected.sort();
    app.get(format!("/?entity={}", keanu.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("items.total", 6)
        .satisfies("items.data", move |items: Vec<Value>| {
            let mut shown: Vec<_> = items.iter().filter_map(|item| item["id"].as_str()).collect();
            shown.sort_unstable();
            shown == expected
        });

    Ok(())
}

#[laravel::test]
async fn deleting_the_values_needs_a_confirmation(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other = User::factory().create().await?;
    let actors = entity_type("Actors").await?;
    let (films, property) = films(&actors, Some(link_value(PropertyKind::Text))).await?;
    let keanu = entity(&actors, "Keanu Reeves").await?;
    let laurence = entity(&actors, "Laurence Fishburne").await?;
    let several = film(
        &admin,
        &property,
        json!([
            { "entity": keanu.id, "value": "Neo" },
            { "entity": laurence.id, "value": "Morpheus" },
            { "entity": keanu.id, "value": "Thomas Anderson" },
        ]),
    )
    .await?;
    let without = film(&admin, &property, json!([laurence.id, { "entity": keanu.id }])).await?;
    let save = |changes: Value, accepted: Value| {
        app.put(format!("/item-types/{}/properties", films.id))
            .acting_as(&admin)
            .json(json!({ "properties": [fields(&property, changes)], "delete_values": accepted }))
    };
    let off = json!({ "link_value": null });
    let refusal = format!("link_values.{}", property.id);

    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("linkValueItemCounts", json!({ property.id.to_string(): 1 }));

    // Another user adds a value once the page is loaded: the server has the last word.
    let others = film(&other, &property, json!([{ "entity": keanu.id, "value": "Neo" }])).await?;
    save(off.clone(), json!([]))
        .await
        .assert_invalid_messages(&[(&refusal, "2")]);
    save(json!({ "link_value": link_value(PropertyKind::Number) }), json!([]))
        .await
        .assert_invalid_messages(&[(&refusal, "2")]);
    save(off.clone(), accepting(&property, 1))
        .await
        .assert_invalid_messages(&[(&refusal, "2")]);
    save(off.clone(), json!([{ "property": keanu.id, "count": 2 }]))
        .await
        .assert_invalid_messages(&[(&refusal, "2")]);
    assert_eq!(rows(&others, &property).await?[0]["value"], "Neo");

    // An item with several rows keeps the property from taking a single entity, whatever is confirmed.
    save(
        json!({ "multiple": false, "link_value": null }),
        accepting(&property, 2),
    )
    .await
    .assert_invalid_messages(&[("properties.0.multiple", "errors.property_has_several")]);

    // Another label deletes nothing.
    let mut renamed = link_value(PropertyKind::Text);
    renamed.label = Some("Character".into());
    save(json!({ "link_value": renamed }), json!([]))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(rows(&others, &property).await?[0]["value"], "Neo");

    let entries = activities().await?.len();
    save(off, accepting(&property, 2))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(rows(&several, &property).await?, json!([keanu.id, laurence.id]));
    assert_eq!(rows(&without, &property).await?, json!([laurence.id, keanu.id]));
    assert_eq!(rows(&others, &property).await?, json!([keanu.id]));
    assert_eq!(activities().await?.len(), entries + 1, "one entry, the property's");
    let entry = last_activity().await?;
    assert_eq!(entry.properties["values_deleted"], 2);
    assert_eq!(entry.attribute_changes["attributes"]["link_value"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn only_the_property_with_more_values_than_accepted_is_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let actors = entity_type("Actors").await?;
    let (films, cast) = films(&actors, Some(link_value(PropertyKind::Text))).await?;
    let crew = create!(films.properties() {
        label: "Crew",
        slug: "crew",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(actors.id),
        multiple: true,
        link_value: Some(link_value(PropertyKind::Text)),
        position: 1,
    })
    .await?;
    let keanu = entity(&actors, "Keanu Reeves").await?;
    let matrix = film(&admin, &cast, json!([{ "entity": keanu.id, "value": "Neo" }])).await?;
    let mut john_wick = film(&admin, &cast, json!([{ "entity": keanu.id, "value": "John" }])).await?;
    let mut values = john_wick.values.clone();
    values.insert(crew.id, json!([{ "entity": keanu.id, "value": "Producer" }]));
    update!(john_wick { values }).await?;
    let save = |of_cast: u64, of_crew: u64| {
        let off = json!({ "link_value": null });
        app.put(format!("/item-types/{}/properties", films.id))
            .acting_as(&admin)
            .json(json!({
                "properties": [fields(&cast, off.clone()), fields(&crew, off)],
                "delete_values": [
                    { "property": cast.id, "count": of_cast },
                    { "property": crew.id, "count": of_crew },
                ],
            }))
    };

    let refused = save(1, 1).await;
    refused.assert_invalid_messages(&[(&format!("link_values.{}", cast.id), "2")]);
    refused.assert_valid(&[&format!("link_values.{}", crew.id)]);
    assert_eq!(rows(&matrix, &cast).await?[0]["value"], "Neo");
    assert_eq!(rows(&john_wick, &crew).await?[0]["value"], "Producer");

    save(2, 1).await.assert_redirect_to("/item-types");
    assert_eq!(rows(&matrix, &cast).await?, json!([keanu.id]));
    assert_eq!(rows(&john_wick, &crew).await?, json!([keanu.id]));

    Ok(())
}

#[laravel::test]
async fn a_property_limited_to_one_entity_loses_its_value_once_confirmed(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let actors = entity_type("Actors").await?;
    let (films, property) = films(&actors, Some(link_value(PropertyKind::Text))).await?;
    let keanu = entity(&actors, "Keanu Reeves").await?;
    let film = film(&admin, &property, json!([{ "entity": keanu.id, "value": "Neo" }])).await?;
    let limit = |accepted: Value| {
        let single = fields(&property, json!({ "multiple": false }));
        app.put(format!("/item-types/{}/properties", films.id))
            .acting_as(&admin)
            .json(json!({ "properties": [single], "delete_values": accepted }))
    };

    limit(json!([]))
        .await
        .assert_invalid_messages(&[(&format!("link_values.{}", property.id), "1")]);
    assert_eq!(rows(&film, &property).await?[0]["value"], "Neo");

    limit(accepting(&property, 1)).await.assert_redirect_to("/item-types");
    assert_eq!(rows(&film, &property).await?, json!([keanu.id]));

    Ok(())
}

#[laravel::test]
async fn another_kind_or_entity_type_deletes_the_values(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let actors = entity_type("Actors").await?;
    let characters = entity_type("Characters").await?;
    let role = LinkValue {
        entity_type_id: Some(characters.id),
        ..link_value(PropertyKind::Entity)
    };
    let (films, property) = films(&actors, Some(role.clone())).await?;
    let keanu = entity(&actors, "Keanu Reeves").await?;
    let neo = entity(&characters, "Neo").await?;
    let matrix = film(
        &admin,
        &property,
        json!([{ "entity": keanu.id, "value": neo.id }, { "entity": keanu.id }]),
    )
    .await?;
    let save = |link_value: LinkValue, accepted: Value| {
        app.put(format!("/item-types/{}/properties", films.id))
            .acting_as(&admin)
            .json(json!({
                "properties": [fields(&property, json!({ "link_value": link_value }))],
                "delete_values": accepted,
            }))
    };
    let of_actors = LinkValue {
        entity_type_id: Some(actors.id),
        ..role
    };

    save(of_actors.clone(), json!([]))
        .await
        .assert_invalid_messages(&[(&format!("link_values.{}", property.id), "1")]);
    // More than there are: some values went since.
    save(of_actors, accepting(&property, 3))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(rows(&matrix, &property).await?, json!([keanu.id]));
    assert_eq!(last_activity().await?.properties["values_deleted"], 1);

    // Without any value left, nothing is asked, and the entry has no number.
    save(link_value(PropertyKind::Number), json!([]))
        .await
        .assert_redirect_to("/item-types");
    let saved = ItemTypeProperty::find_or_fail(property.id).await?;
    assert_eq!(saved.link_value, Some(link_value(PropertyKind::Number)));
    assert!(last_activity().await?.properties.get("values_deleted").is_none());

    Ok(())
}
