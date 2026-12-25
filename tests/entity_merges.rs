//! Merging two entities of a type into one: who may, what the dialog compares, and what becomes of the links to the one
//! that is deleted, of the titles that show it, of its image and of the log. `concurrent_saves.rs` has the saves made at
//! the same time.

use app::models::{
    Entity, EntityType, EntityTypeProperty, Header, Item, ItemType, ItemTypeProperty, LinkValue, PropertyKind,
    PropertyValues, User,
};
use app::testing::{activities, image_files, last_activity};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::str::Ulid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

/// A type titled by its first property, the text `name`, or by its `country` when it links to one.
async fn entity_type(plural: &str, country: Option<&EntityType>) -> laravel::Result<(EntityType, Ulid, Ulid)> {
    let (name, link) = (laravel::str::ulid(), laravel::str::ulid());
    let title = if country.is_some() { link } else { name };
    let header: Header = serde_json::from_value(json!({
        "subtitle_position": "below",
        "templates": [{ "title": [{ "property": title, "prefix": "", "suffix": "" }], "subtitle": [] }],
    }))?;
    let entity_type = create!(EntityType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
        allows_image: true,
        header,
    })
    .await?;
    create!(entity_type.properties() {
        id: name,
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;
    if let Some(country) = country {
        create!(entity_type.properties() {
            id: link,
            label: "Country",
            slug: "country",
            kind: PropertyKind::Entity,
            required: false,
            linked_entity_type_id: Some(country.id),
            multiple: true,
            position: 1,
        })
        .await?;
    }

    Ok((entity_type, name, link))
}

async fn entity(entity_type: &EntityType, title: &str, values: impl Into<PropertyValues>) -> laravel::Result<Entity> {
    create!(Entity::factory() { entity_type_id: entity_type.id, title: Some(title), values: values.into() }).await
}

/// Several entities of a type, with a value of the kind `value` for each.
async fn item_link(
    item_type: &ItemType,
    slug: &str,
    entity_type: &EntityType,
    value: Option<(PropertyKind, Option<Ulid>)>,
) -> laravel::Result<ItemTypeProperty> {
    create!(item_type.properties() {
        label: slug,
        slug,
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(entity_type.id),
        multiple: true,
        link_value: value.map(|(kind, entity_type_id)| LinkValue {
            label: Some("Value".into()),
            kind,
            entity_type_id,
            required: false,
            rules: None,
        }),
        position: 0,
    })
    .await
}

async fn merge(app: &Application, user: &User, kept: &Entity, deleted: &Entity) -> TestResponse {
    app.post(format!("/entities/{}/merge", kept.id))
        .from("/entities/authors?page=1")
        .acting_as(user)
        .json(json!({ "with": deleted.id }))
        .await
}

async fn compare(app: &Application, user: &User, entity: &Entity, other: &Entity) -> TestResponse {
    app.get(format!("/entities/{}/merge?with={}", entity.id, other.id))
        .acting_as(user)
        .header("Accept", "application/json")
        .await
}

async fn values_of(entity: &Entity) -> laravel::Result<PropertyValues> {
    Ok(Entity::find_or_fail(entity.id).await?.values.0)
}

#[laravel::test]
async fn only_those_who_manage_entity_types_merge_two_entities_of_a_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let (authors, ..) = entity_type("Authors", None).await?;
    let (countries, ..) = entity_type("Countries", None).await?;
    let kept = entity(&authors, "J.R.R. Tolkien", []).await?;
    let deleted = entity(&authors, "Tolkien, J. R. R.", []).await?;
    let country = entity(&countries, "France", []).await?;
    let gone = entity(&authors, "Gone", []).await?;
    gone.clone().delete().await?;

    merge(&app, &user, &kept, &deleted).await.assert_forbidden();
    compare(&app, &user, &kept, &deleted).await.assert_forbidden();
    for refused in [&country, &kept, &gone] {
        for response in [
            merge(&app, &admin, &kept, refused).await,
            compare(&app, &admin, &kept, refused).await,
        ] {
            response.assert_invalid_messages(&[("with", "errors.entity_to_merge")]);
        }
    }
    merge(&app, &admin, &gone, &kept).await.assert_not_found();
    assert_eq!(Entity::query().count().await?, 3);

    merge(&app, &admin, &kept, &deleted)
        .await
        .assert_redirect_to("/entities/authors?page=1");
    assert!(Entity::find(deleted.id).await?.is_none());
    assert_eq!(Entity::find_or_fail(kept.id).await?.updated_at, kept.updated_at);

    Ok(())
}

#[laravel::test]
async fn the_dialog_compares_the_two_and_what_uses_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (countries, ..) = entity_type("Countries", None).await?;
    let (publishers, _, country) = entity_type("Publishers", Some(&countries)).await?;
    let neighbour = create!(countries.properties() {
        label: "Neighbour",
        slug: "neighbour",
        kind: PropertyKind::Entity,
        required: false,
        linked_entity_type_id: Some(countries.id),
        position: 1,
    })
    .await?;
    let books = ItemType::factory().create().await?;
    let origin = item_link(&books, "origin", &countries, None).await?;
    let belgium = entity(&countries, "Belgium", []).await?;
    let france = entity(&countries, "France", [(neighbour.id, json!([belgium.id]))]).await?;
    // The link between the two goes with the merge.
    let republic = entity(&countries, "French Republic", [(neighbour.id, json!([france.id]))]).await?;
    entity(&publishers, "France", [(country, json!([france.id, republic.id]))]).await?;
    // In someone else's collection.
    create!(Item::factory() {
        item_type_id: books.id,
        values: PropertyValues::from([(origin.id, json!([republic.id]))]),
    })
    .await?;

    let compared: Value = serde_json::from_str(&compare(&app, &admin, &france, &republic).await.assert_ok().text())?;

    assert_eq!(compared["entities"][0]["id"], json!(france.id));
    assert_eq!(compared["entities"][1]["id"], json!(republic.id));
    assert_eq!(
        compared["linkedEntities"][belgium.id.to_string()]["title"],
        json!("Belgium")
    );
    assert_eq!(compared["itemCounts"], json!({ republic.id.to_string(): 1 }));
    let one_publisher = json!({ publishers.id.to_string(): 1 });
    assert_eq!(
        compared["entityCounts"],
        json!({ france.id.to_string(): one_publisher, republic.id.to_string(): one_publisher })
    );

    Ok(())
}

#[laravel::test]
async fn every_link_leads_to_the_entity_kept_in_each_of_its_shapes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let owner = User::factory().create().await?;
    let (authors, ..) = entity_type("Authors", None).await?;
    let (roles, ..) = entity_type("Roles", None).await?;
    let kept = entity(&authors, "J.R.R. Tolkien", []).await?;
    let deleted = entity(&authors, "Tolkien, J. R. R.", []).await?;
    let other = entity(&authors, "Neil Gaiman", []).await?;
    let role = entity(&roles, "Writer", []).await?;
    let books = ItemType::factory().create().await?;
    let plain = item_link(&books, "authors", &authors, None).await?;
    let valued = item_link(&books, "credits", &authors, Some((PropertyKind::Text, None))).await?;
    let value = item_link(&books, "roles", &roles, Some((PropertyKind::Entity, Some(authors.id)))).await?;
    let text = json!(deleted.id);
    let book = create!(Item::factory() {
        user_id: owner.id,
        item_type_id: books.id,
        values: PropertyValues::from([
            (plain.id, json!([other.id, deleted.id])),
            // A plain id, as one saved before its property associated a value. The last value only looks like a link.
            (valued.id, json!([deleted.id, { "entity": other.id, "value": text }])),
            (value.id, json!([{ "entity": role.id, "value": deleted.id }, { "entity": role.id }])),
        ]),
    })
    .await?;
    let untouched = create!(Item::factory() {
        item_type_id: books.id,
        values: PropertyValues::from([(plain.id, json!([kept.id]))]),
    })
    .await?;

    merge(&app, &admin, &kept, &deleted).await.assert_redirect();

    let merged = Item::find_or_fail(book.id).await?;
    assert_eq!(
        merged.values.0,
        PropertyValues::from([
            (plain.id, json!([other.id, kept.id])),
            (
                valued.id,
                json!([{ "entity": kept.id }, { "entity": other.id, "value": text }])
            ),
            (
                value.id,
                json!([{ "entity": role.id, "value": kept.id }, { "entity": role.id }])
            ),
        ])
    );
    assert_eq!(merged.updated_at, book.updated_at);
    assert_eq!(Item::find_or_fail(untouched.id).await?.values, untouched.values);
    let entry = last_activity().await?;
    assert_eq!(entry.properties["items_changed"], json!(1));

    Ok(())
}

#[laravel::test]
async fn an_item_that_had_both_keeps_two_rows_only_when_their_values_differ(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (actors, ..) = entity_type("Actors", None).await?;
    let films = ItemType::factory().create().await?;
    let plain = item_link(&films, "actors", &actors, None).await?;
    let valued = item_link(&films, "cast", &actors, Some((PropertyKind::Text, None))).await?;
    let nested = item_link(
        &films,
        "doubles",
        &actors,
        Some((PropertyKind::Entity, Some(actors.id))),
    )
    .await?;
    let kept = entity(&actors, "Keanu Reeves", []).await?;
    let deleted = entity(&actors, "Reeves, Keanu", []).await?;
    let other = entity(&actors, "Carrie-Anne Moss", []).await?;
    let (k, d, o) = (kept.id, deleted.id, other.id);
    let row = |entity: Ulid, value: &str| match value {
        "" => json!({ "entity": entity }),
        value => json!({ "entity": entity, "value": value }),
    };
    let (neo, smith, none) = ("Neo", "Smith", "");
    let double = |entity: Ulid, of: Ulid| json!({ "entity": entity, "value": of });
    let cases = [
        (plain.id, json!([d, o, k]), json!([k, o])),
        (
            valued.id,
            json!([row(k, neo), row(o, none), row(d, smith)]),
            json!([row(k, neo), row(o, none), row(k, smith)]),
        ),
        (
            valued.id,
            json!([row(d, neo), row(o, none), row(k, neo)]),
            json!([row(k, neo), row(o, none)]),
        ),
        // The value takes the place of the first, whichever has it.
        (
            valued.id,
            json!([row(k, none), row(o, none), row(d, neo)]),
            json!([row(k, neo), row(o, none)]),
        ),
        (
            valued.id,
            json!([row(k, neo), row(o, none), row(d, none)]),
            json!([row(k, neo), row(o, none)]),
        ),
        (valued.id, json!([row(d, none), row(k, none)]), json!([row(k, none)])),
        (
            valued.id,
            json!([row(k, neo), row(k, neo), row(d, neo), row(d, smith), row(k, none)]),
            json!([row(k, neo), row(k, smith)]),
        ),
        // What the merge doesn't bring together stays, even the same rows.
        (
            valued.id,
            json!([row(o, neo), row(d, neo), row(d, neo), row(o, neo)]),
            json!([row(o, neo), row(k, neo), row(k, neo), row(o, neo)]),
        ),
        // The two can also meet as the values of another entity.
        (
            nested.id,
            json!([double(o, d), double(o, k), double(d, o), double(o, o)]),
            json!([double(o, k), double(k, o), double(o, o)]),
        ),
    ];
    let mut items = Vec::new();
    for (property, before, _) in &cases {
        let values = PropertyValues::from([(*property, before.clone())]);
        items.push(create!(Item::factory() { item_type_id: films.id, values }).await?);
    }

    merge(&app, &admin, &kept, &deleted).await.assert_redirect();

    for (item, (property, before, after)) in items.iter().zip(&cases) {
        assert_eq!(Item::find_or_fail(item.id).await?.values[property], *after, "{before}");
    }

    Ok(())
}

#[laravel::test]
async fn an_entity_never_links_to_itself_after_a_merge(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (people, name, _) = entity_type("People", None).await?;
    let link = async |slug: &str, position: i32, link_value: Option<LinkValue>| {
        create!(people.properties() {
            label: slug,
            slug,
            kind: PropertyKind::Entity,
            required: false,
            linked_entity_type_id: Some(people.id),
            multiple: true,
            link_value,
            position,
        })
        .await
    };
    let friends: EntityTypeProperty = link("friends", 1, None).await?;
    let parent: EntityTypeProperty = link("parent", 2, None).await?;
    let met_by = LinkValue {
        label: Some("Through".into()),
        kind: PropertyKind::Entity,
        entity_type_id: Some(people.id),
        required: false,
        rules: None,
    };
    let met: EntityTypeProperty = link("met", 3, Some(met_by)).await?;
    let other = entity(&people, "Edith", []).await?;
    let third = entity(&people, "Priscilla", []).await?;
    let fourth = entity(&people, "Michael", []).await?;
    let kept = entity(&people, "Ronald", []).await?;
    let deleted = entity(&people, "John", [(friends.id, json!([kept.id, other.id]))]).await?;
    let values = PropertyValues::from([
        (name, json!("Ronald")),
        (friends.id, json!([deleted.id, other.id])),
        (parent.id, json!([deleted.id])),
        (
            met.id,
            json!([
                { "entity": other.id, "value": deleted.id },
                { "entity": other.id, "value": deleted.id },
                { "entity": third.id, "value": deleted.id },
                { "entity": third.id },
                { "entity": fourth.id, "value": other.id },
                { "entity": fourth.id, "value": deleted.id },
            ]),
        ),
    ]);
    update!(Entity::query().filter(Entity::id.eq(kept.id)) { values }).await?;
    let values = PropertyValues::from([(friends.id, json!([kept.id, deleted.id]))]);
    update!(Entity::query().filter(Entity::id.eq(other.id)) { values }).await?;

    merge(&app, &admin, &kept, &deleted).await.assert_redirect();

    // Nothing of the other one comes, nor a link to itself.
    assert_eq!(
        values_of(&kept).await?,
        PropertyValues::from([
            (name, json!("Ronald")),
            (friends.id, json!([other.id])),
            (
                met.id,
                json!([
                    { "entity": other.id },
                    { "entity": third.id },
                    { "entity": fourth.id, "value": other.id },
                ]),
            ),
        ])
    );
    assert_eq!(
        values_of(&other).await?,
        PropertyValues::from([(friends.id, json!([kept.id]))])
    );
    let entry = last_activity().await?;
    assert_eq!(entry.properties["entities_changed"], json!(1));

    Ok(())
}

#[laravel::test]
async fn the_titles_that_showed_the_entity_deleted_show_the_one_kept(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (countries, ..) = entity_type("Countries", None).await?;
    let (publishers, _, country) = entity_type("Publishers", Some(&countries)).await?;
    let (imprints, _, publisher) = entity_type("Imprints", Some(&publishers)).await?;
    let kept = entity(&countries, "United States", []).await?;
    let deleted = entity(&countries, "USA", []).await?;
    let one = entity(&publishers, "USA", [(country, json!([deleted.id]))]).await?;
    let both = entity(
        &publishers,
        "United States, USA",
        [(country, json!([kept.id, deleted.id]))],
    )
    .await?;
    let imprint = entity(&imprints, "USA", [(publisher, json!([one.id]))]).await?;
    let long_ago: Timestamp = "2026-01-02T03:04:05Z".parse().expect("a time");
    update!(Entity::query() { updated_at: long_ago }).await?;

    merge(&app, &admin, &kept, &deleted).await.assert_redirect();

    for entity in [&one, &both, &imprint] {
        let entity = Entity::find_or_fail(entity.id).await?;
        assert_eq!(entity.title.as_deref(), Some("United States"));
        assert_eq!(entity.updated_at, long_ago);
    }

    Ok(())
}

#[laravel::test]
async fn the_titles_stored_no_longer_have_the_entity_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (countries, name, _) = entity_type("Countries", None).await?;
    let neighbour = create!(countries.properties() {
        label: "Neighbour",
        slug: "neighbour",
        kind: PropertyKind::Entity,
        required: false,
        linked_entity_type_id: Some(countries.id),
        multiple: true,
        position: 1,
    })
    .await?;
    let shows = |title: Ulid, subtitle: Ulid| -> laravel::Result<Header> {
        let part = |property: Ulid| json!([{ "property": property, "prefix": "", "suffix": "" }]);

        Ok(serde_json::from_value(json!({
            "subtitle_position": "below",
            "templates": [
                { "title": part(title), "subtitle": part(subtitle) },
                { "title": part(title), "subtitle": [] },
            ],
        }))?)
    };
    let header = shows(name, neighbour.id)?;
    update!(EntityType::query().filter(EntityType::id.eq(countries.id)) { header }).await?;
    let deleted = entity(&countries, "USA", [(name, json!("USA"))]).await?;
    let kept = create!(Entity::factory() {
        entity_type_id: countries.id,
        title: Some("United States"),
        sort_title: Some("USA"),
        values: PropertyValues::from([(name, json!("United States")), (neighbour.id, json!([deleted.id]))]),
    })
    .await?;

    let item_type = ItemType::factory().create().await?;
    let link = item_link(&item_type, "country", &countries, None).await?;
    let header = shows(link.id, link.id)?;
    update!(ItemType::query().filter(ItemType::id.eq(item_type.id)) { header }).await?;
    let item = create!(Item::factory() {
        item_type_id: item_type.id,
        title: Some("USA"),
        sort_title: Some("USA"),
        values: PropertyValues::from([(link.id, json!([deleted.id]))]),
    })
    .await?;

    merge(&app, &admin, &kept, &deleted).await.assert_redirect();

    let kept = Entity::find_or_fail(kept.id).await?;
    assert_eq!(kept.title.as_deref(), Some("United States"));
    assert_eq!(kept.sort_title.as_deref(), Some("United States"));
    let item = Item::find_or_fail(item.id).await?;
    assert_eq!(item.title.as_deref(), Some("United States"));
    let sort_title = item.sort_title.expect("a sort title");
    assert_eq!(sort_title.matches("United States").count(), 2);
    assert!(!sort_title.contains("USA"));

    Ok(())
}

#[laravel::test]
async fn only_the_files_of_the_entity_deleted_go(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().admin().create().await?;
    let (authors, name, _) = entity_type("Authors", None).await?;
    let mut entities = Vec::new();
    for title in ["J.R.R. Tolkien", "Tolkien, J. R. R."] {
        app.post("/entities")
            .acting_as(&admin)
            .form([
                ("entity_type_id", authors.id.to_string()),
                ("values", json!({ name.to_string(): title }).to_string()),
            ])
            .attach("image", Attachment::fake_image("portrait.png", 300, 400))
            .await
            .assert_redirect();
        entities.push(Entity::query().filter(Entity::title.eq(title)).first_or_fail().await?);
    }
    let [kept, deleted] = &entities[..] else {
        panic!("two entities");
    };

    merge(&app, &admin, kept, deleted).await.assert_redirect();

    let image = Entity::find_or_fail(kept.id).await?.image.expect("its own image");
    assert_eq!(Some(&image), kept.image.as_ref());
    let folder = format!("images/{}/", image.id);
    // The files go in the background; listing them fails while a folder is on its way out.
    for _ in 0..100 {
        if image_files()
            .await
            .is_ok_and(|left| left.len() == 5 && left.iter().all(|file| file.starts_with(&folder)))
        {
            return Ok(());
        }
        laravel::task::sleep(20.milliseconds()).await;
    }
    panic!("other files are left: {:?}", image_files().await?);
}

#[laravel::test]
async fn a_merge_is_a_single_entry_in_the_history_of_the_entity_kept(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let reader = User::factory().create().await?;
    let (authors, ..) = entity_type("Authors", None).await?;
    let books = ItemType::factory().create().await?;
    let author = item_link(&books, "author", &authors, None).await?;
    let kept = entity(&authors, "J.R.R. Tolkien", []).await?;
    let deleted = entity(&authors, "Tolkien, J. R. R.", []).await?;
    for _ in 0..2 {
        let values = PropertyValues::from([(author.id, json!([deleted.id]))]);
        create!(Item::factory() { item_type_id: books.id, values }).await?;
    }
    let before = activities().await?.len();

    merge(&app, &admin, &kept, &deleted).await.assert_redirect();

    assert_eq!(activities().await?.len(), before + 1);
    let entry = last_activity().await?;
    let merged = json!({ "title": "Tolkien, J. R. R.", "singular": "Author" });
    assert_eq!(entry.log_name.as_deref(), Some("entities"));
    assert_eq!(entry.event.as_deref(), Some("merged"));
    assert_eq!(entry.subject_id.map(String::from), Some(kept.id.to_string()));
    assert_eq!(entry.causer_id.map(String::from), Some(admin.id.to_string()));
    assert_eq!(
        entry.properties,
        json!({
            "title": "J.R.R. Tolkien",
            "entity_type_id": authors.id,
            "singular": "Author",
            "gender": "masculine",
            "merged": merged,
            "items_changed": 2,
            "entities_changed": 0,
        })
    );

    // Its readers may not know what is in the collections of others.
    let history = app
        .get(format!("/entities/{}/history", kept.id))
        .acting_as(&reader)
        .await
        .assert_ok()
        .text();
    let history: Value = serde_json::from_str(&history)?;
    assert_eq!(history["entries"][0]["event"], json!("merged"));
    assert_eq!(history["entries"][0]["properties"], json!({ "merged": merged }));

    Ok(())
}
