//! Properties of entity types that link to other entities, like the country of a publisher: what they accept, the titles
//! that depend on them, and what they keep from being deleted. `concurrent_saves.rs` has what happens at the same time.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::actions::entities;
use app::actions::images::ImageChange;
use app::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, LinkValue, PropertyKind, PropertyValues, User,
};
use app::testing::{activities, last_activity};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

/// A type whose first property is the text `name`, then a property that links to each type of `links`, named by its
/// slug. Its title is its name.
async fn entity_type(plural: &str, links: &[(&str, &EntityType)]) -> laravel::Result<EntityType> {
    let entity_type = create!(EntityType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
    })
    .await?;
    create!(entity_type.properties() {
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;
    for (position, (slug, linked)) in (1..).zip(links) {
        link(&entity_type, slug, linked, position).await?;
    }

    Ok(entity_type)
}

async fn link(
    entity_type: &EntityType,
    slug: &str,
    linked: &EntityType,
    position: i32,
) -> laravel::Result<EntityTypeProperty> {
    create!(entity_type.properties() {
        label: format!("The {slug}"),
        slug,
        kind: PropertyKind::Entity,
        required: false,
        linked_entity_type_id: Some(linked.id),
        multiple: false,
        position,
    })
    .await
}

async fn property(entity_type: &EntityType, slug: &str) -> laravel::Result<EntityTypeProperty> {
    entity_type
        .properties()
        .filter(EntityTypeProperty::slug.eq(slug))
        .first_or_fail()
        .await
}

/// The `values`, by the slugs of their properties, as a form sends them.
async fn values(entity_type: &EntityType, values: Value) -> laravel::Result<HashMap<String, Value>> {
    let mut fields = HashMap::new();
    for (slug, value) in values.as_object().expect("values by slug") {
        fields.insert(property(entity_type, slug).await?.id.to_string(), value.clone());
    }

    Ok(fields)
}

async fn entity(entity_type: &EntityType, fields: Value) -> laravel::Result<Entity> {
    let fields = values(entity_type, fields).await?;

    entities::create(entity_type.id, fields.into(), ImageChange::Keep, None, true).await
}

async fn title(entity: &Entity) -> laravel::Result<Option<String>> {
    Ok(Entity::find_or_fail(entity.id).await?.title)
}

async fn edit(app: &Application, user: &User, entity: &Entity, fields: Value) -> laravel::Result<TestResponse> {
    let entity_type = EntityType::find_or_fail(entity.entity_type_id).await?;
    let fields = values(&entity_type, fields).await?;

    Ok(app
        .put(format!("/entities/{}", entity.id))
        .acting_as(user)
        .json(json!({ "values": fields }))
        .await)
}

fn header(title: Value) -> Value {
    json!({ "header": { "subtitle_position": "below", "templates": [{ "title": title }] } })
}

/// Give the type a title made of the properties with these slugs.
async fn save_title(app: &Application, admin: &User, entity_type: &EntityType, slugs: &[&str]) -> TestResponse {
    let entries: Vec<Value> = slugs.iter().map(|slug| json!({ "property": slug })).collect();

    app.put(format!("/entity-types/{}/header", entity_type.id))
        .acting_as(admin)
        .json(header(entries.into()))
        .await
}

/// The properties of the type as a form sends them, each through `edit`.
async fn fields(entity_type: &EntityType, edit: impl Fn(&mut Value)) -> laravel::Result<Value> {
    let properties = entity_type
        .properties()
        .order_by(EntityTypeProperty::position)
        .get()
        .await?;
    let mut fields = serde_json::to_value(properties)?;
    fields.as_array_mut().expect("a list").iter_mut().for_each(edit);

    Ok(json!({ "properties": fields }))
}

async fn save_properties(app: &Application, admin: &User, entity_type: &EntityType, form: Value) -> TestResponse {
    app.put(format!("/entity-types/{}/properties", entity_type.id))
        .acting_as(admin)
        .json(form)
        .await
}

#[laravel::test]
async fn an_entity_type_links_to_others_and_to_itself(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[]).await?;
    let mut form = fields(&publishers, |_| ()).await?;
    let added = form["properties"].as_array_mut().expect("a list");
    added.push(json!({
        "label": "Offices", "slug": "offices", "kind": "entity", "entity_type_id": countries.id, "multiple": true,
        "link_value": { "label": "Since", "kind": "number", "required": true },
    }));
    added.push(json!({ "label": "Parent", "slug": "parent", "kind": "entity", "entity_type_id": publishers.id }));
    save_properties(&app, &admin, &publishers, form)
        .await
        .assert_redirect_to("/entity-types");

    let offices = property(&publishers, "offices").await?;
    assert_eq!(offices.linked_entity_type_id, Some(countries.id));
    assert!(offices.multiple);
    let logged = &last_activity().await?.attribute_changes["attributes"];
    assert_eq!(logged["linked_entity_type_id"], publishers.id.to_string());
    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("entityTypes.1.properties.1.entity_type_id", countries.id.to_string())
        .equals("entityTypes.1.properties.1.link_value.label", "Since")
        .equals("entityTypes.1.properties.2.entity_type_id", publishers.id.to_string())
        // A link to itself doesn't keep a type from being deleted.
        .equals("linkedEntityTypes", json!({ countries.id.to_string(): ["Publishers"] }));

    let france = entity(&countries, json!({ "name": "France" })).await?;
    let orbit = entity(&publishers, json!({ "name": "Orbit" })).await?;
    let row = json!([{ "entity": france.id, "value": 1960 }]);
    edit(
        &app,
        &admin,
        &orbit,
        json!({ "name": "Orbit", "offices": row, "parent": [orbit.id] }),
    )
    .await?
    .assert_redirect();
    assert_eq!(Entity::find_or_fail(orbit.id).await?.values[&offices.id], row);

    Ok(())
}

#[laravel::test]
async fn the_wizard_creates_a_type_that_links_to_another(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let name = property(&countries, "name").await?;
    app.post("/entity-types")
        .acting_as(&admin)
        .json(json!({
            "singular": "Publisher", "plural": "Publishers", "gender": "masculine", "slug": "publishers",
            "properties": [{ "label": "Country", "slug": "country", "kind": "entity", "entity_type_id": countries.id }],
            "header": header(json!([{ "property": "country", "fields": [{ "property": name.id }] }]))["header"],
            "layout": { "list": ["country"], "fields": { "country": [{ "property": name.id, "prefix": "· " }] } },
        }))
        .await
        .assert_redirect_to("/entity-types");

    let created = EntityType::query()
        .filter(EntityType::slug.eq("publishers"))
        .first_or_fail()
        .await?;
    let country = property(&created, "country").await?;
    assert_eq!(created.header.templates[0].title[0].fields[0].property, name.id);
    let layout = created.layout.expect("a layout");
    assert_eq!(layout.list, [country.id]);
    assert_eq!(layout.fields[&country.id][0].prefix, "· ");

    Ok(())
}

#[laravel::test]
async fn an_entity_links_only_to_entities_its_property_accepts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let gollancz = entity(&publishers, json!({ "name": "Gollancz" })).await?;
    let (france, canada) = (
        entity(&countries, json!({ "name": "France" })).await?,
        entity(&countries, json!({ "name": "Canada" })).await?,
    );
    let error = format!("values.{}", property(&publishers, "country").await?.id);

    for refused in [
        json!([gollancz.id]),
        json!([laravel::str::ulid()]),
        json!([france.id, canada.id]),
        json!([{ "entity": france.id, "value": "x" }]),
        json!("France"),
    ] {
        edit(&app, &user, &gollancz, json!({ "country": refused }))
            .await?
            .assert_invalid_messages(&[(&error, "errors.invalid")]);
    }

    Ok(())
}

#[laravel::test]
async fn the_page_and_the_field_get_the_linked_entities_with_the_fields_they_show(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let name = property(&countries, "name").await?;
    save_title(&app, &admin, &countries, &["name"]).await.assert_redirect();
    app.put(format!("/entity-types/{}/header", publishers.id))
        .acting_as(&admin)
        .json(header(json!([
            { "property": "name" },
            { "property": "country", "prefix": "(", "suffix": ")", "fields": [{ "property": name.id }] },
        ])))
        .await
        .assert_redirect();
    let france = entity(&countries, json!({ "name": "France" })).await?;
    let gallimard = entity(&publishers, json!({ "name": "Gallimard", "country": [france.id] })).await?;
    assert_eq!(gallimard.title.as_deref(), Some("Gallimard (France)"));

    let shown = json!({ france.id.to_string(): { "title": "France", "values": { name.id.to_string(): "France" } } });
    app.get("/entities/publishers")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("entityTypes", 2)
        .equals("linkedEntities", shown.clone());
    app.get("/entities/publishers/options?search=gallimard")
        .acting_as(&admin)
        .await
        .assert_json_path("entities.0.id", gallimard.id.to_string())
        .assert_json_path("linkedEntities", shown);

    Ok(())
}

#[laravel::test]
async fn a_page_of_entities_loads_those_they_link_to_at_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let queries = Arc::new(AtomicUsize::new(0));
    let counted = queries.clone();
    db::listen(move |_| {
        counted.fetch_add(1, Ordering::Relaxed);
    });
    let add = async |number: usize| -> laravel::Result<()> {
        let country = entity(&countries, json!({ "name": format!("Country {number}") })).await?;
        entity(
            &publishers,
            json!({ "name": format!("Publisher {number}"), "country": [country.id] }),
        )
        .await?;
        Ok(())
    };
    let count = async |entities: usize| {
        queries.store(0, Ordering::Relaxed);
        app.get("/entities/publishers")
            .acting_as(&admin)
            .await
            .assert_inertia()
            .has_count("entities.data", entities)
            .has_count("linkedEntities", entities);
        queries.load(Ordering::Relaxed)
    };

    add(0).await?;
    // The permissions of the user are loaded once.
    count(1).await;
    let for_one = count(1).await;
    for number in 1..30 {
        add(number).await?;
    }

    assert!(for_one > 0);
    assert_eq!(count(30).await, for_one);

    Ok(())
}

#[laravel::test]
async fn renaming_an_entity_changes_the_titles_that_show_it_at_every_level(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let continents = entity_type("Continents", &[]).await?;
    let countries = entity_type("Countries", &[("continent", &continents)]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let imprints = entity_type("Imprints", &[("publisher", &publishers)]).await?;
    for (entity_type, title) in [
        (&continents, ["name"].as_slice()),
        (&countries, &["name", "continent"]),
        (&publishers, &["name", "country"]),
        (&imprints, &["publisher"]),
    ] {
        save_title(&app, &admin, entity_type, title).await.assert_redirect();
    }
    let europe = entity(&continents, json!({ "name": "Europa" })).await?;
    let asia = entity(&continents, json!({ "name": "Asia" })).await?;
    let france = entity(&countries, json!({ "name": "France", "continent": [europe.id] })).await?;
    let japan = entity(&countries, json!({ "name": "Japan", "continent": [asia.id] })).await?;
    let gallimard = entity(&publishers, json!({ "name": "Gallimard", "country": [france.id] })).await?;
    let kodansha = entity(&publishers, json!({ "name": "Kodansha", "country": [japan.id] })).await?;
    let folio = entity(&imprints, json!({ "publisher": [gallimard.id] })).await?;
    assert_eq!(title(&folio).await?.as_deref(), Some("Gallimard France Europa"));
    // Another imprint already has the title that this one is about to get.
    let twin = entity(&imprints, json!({ "name": "Twin", "publisher": [gallimard.id] })).await?;
    let books = ItemType::factory().create().await?;
    let publisher = create!(books.properties() {
        label: "Publisher",
        slug: "publisher",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(publishers.id),
        position: 0,
    })
    .await?;
    create!(Item {
        user_id: admin.id,
        item_type_id: books.id,
        values: PropertyValues::from([(publisher.id, json!([gallimard.id]))]),
    })
    .await?;
    let entries = activities().await?.len();

    edit(&app, &admin, &europe, json!({ "name": "Europe" }))
        .await?
        .assert_redirect()
        .assert_valid(&["duplicate"]);

    assert_eq!(title(&france).await?.as_deref(), Some("France Europe"));
    assert_eq!(title(&gallimard).await?.as_deref(), Some("Gallimard France Europe"));
    for imprint in [&folio, &twin] {
        assert_eq!(title(imprint).await?.as_deref(), Some("Gallimard France Europe"));
    }
    assert_eq!(title(&kodansha).await?.as_deref(), Some("Kodansha Japan Asia"));
    assert_eq!(
        activities().await?.len(),
        entries + 1,
        "one entry, that of the renamed entity"
    );
    app.get("/entities/imprints/options?search=france%20europe")
        .acting_as(&admin)
        .await
        .assert_json_count_at("entities", 2);
    app.get("/").acting_as(&admin).await.assert_inertia().equals(
        &format!("linkedEntities.{}.title", gallimard.id),
        "Gallimard France Europe",
    );

    Ok(())
}

#[laravel::test]
async fn a_failed_save_leaves_every_title(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    save_title(&app, &admin, &countries, &["name"]).await.assert_redirect();
    save_title(&app, &admin, &publishers, &["country"])
        .await
        .assert_redirect();
    let france = entity(&countries, json!({ "name": "France" })).await?;
    entity(&countries, json!({ "name": "Canada" })).await?;
    let publisher = entity(&publishers, json!({ "country": [france.id] })).await?;

    edit(&app, &admin, &france, json!({ "name": "Canada" }))
        .await?
        .assert_invalid_messages(&[("duplicate", "Canada")]);

    assert_eq!(title(&publisher).await?.as_deref(), Some("France"));

    Ok(())
}

#[laravel::test]
async fn a_title_follows_the_fields_the_headers_and_the_formats_it_shows(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let code = create!(countries.properties() {
        label: "Code",
        slug: "code",
        kind: PropertyKind::Text,
        required: false,
        position: 1,
    })
    .await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let imprints = entity_type("Imprints", &[("country", &countries)]).await?;
    save_title(&app, &admin, &countries, &["name"]).await.assert_redirect();
    save_title(&app, &admin, &imprints, &["country"])
        .await
        .assert_redirect();
    app.put(format!("/entity-types/{}/header", publishers.id))
        .acting_as(&admin)
        .json(header(
            json!([{ "property": "country", "fields": [{ "property": code.id }] }]),
        ))
        .await
        .assert_redirect();
    let france = entity(&countries, json!({ "name": "France", "code": "9782070368228" })).await?;
    let publisher = entity(&publishers, json!({ "country": [france.id] })).await?;
    let imprint = entity(&imprints, json!({ "country": [france.id] })).await?;
    assert_eq!(title(&publisher).await?.as_deref(), Some("9782070368228"));

    // A field that isn't in the title of the country itself.
    let form = fields(&countries, |field| {
        if field["slug"] == "code" {
            field["rules"] = json!({ "format": "isbn" });
        }
    })
    .await?;
    save_properties(&app, &admin, &countries, form).await.assert_redirect();
    assert_eq!(title(&publisher).await?.as_deref(), Some("978-2-07-036822-8"));

    save_title(&app, &admin, &countries, &["code"]).await.assert_redirect();
    assert_eq!(title(&imprint).await?.as_deref(), Some("978-2-07-036822-8"));

    edit(
        &app,
        &admin,
        &france,
        json!({ "name": "France", "code": "9782070612758" }),
    )
    .await?
    .assert_redirect();
    for entity in [&publisher, &imprint] {
        assert_eq!(title(entity).await?.as_deref(), Some("978-2-07-061275-8"));
    }

    Ok(())
}

#[laravel::test]
async fn a_title_does_without_an_untitled_entity(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let imprints = entity_type("Imprints", &[("country", &countries)]).await?;
    save_title(&app, &admin, &countries, &["name"]).await.assert_redirect();
    save_title(&app, &admin, &imprints, &["country"])
        .await
        .assert_redirect();
    app.put(format!("/entity-types/{}/header", publishers.id))
        .acting_as(&admin)
        .json(header(json!([
            { "property": "name" },
            { "property": "country", "prefix": "(", "suffix": ")" },
        ])))
        .await
        .assert_redirect();
    let unnamed = entity(&countries, json!({})).await?;
    let publisher = entity(&publishers, json!({ "name": "Gallimard", "country": [unnamed.id] })).await?;
    let imprint = entity(&imprints, json!({ "country": [unnamed.id] })).await?;
    assert_eq!(publisher.title.as_deref(), Some("Gallimard"));
    assert_eq!(imprint.title, None);

    edit(&app, &admin, &unnamed, json!({ "name": "France" }))
        .await?
        .assert_redirect();

    assert_eq!(title(&publisher).await?.as_deref(), Some("Gallimard (France)"));
    assert_eq!(title(&imprint).await?.as_deref(), Some("France"));

    Ok(())
}

#[laravel::test]
async fn a_header_whose_title_would_need_itself_is_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let cities = entity_type("Cities", &[("country", &countries)]).await?;
    let publishers = entity_type("Publishers", &[("city", &cities)]).await?;
    link(&countries, "publisher", &publishers, 1).await?;
    link(&countries, "capital", &cities, 2).await?;
    for (entity_type, slugs) in [(&cities, ["name", "country"]), (&publishers, ["name", "city"])] {
        save_title(&app, &admin, entity_type, &slugs).await.assert_redirect();
    }

    // Through one other type, and through two.
    for slug in ["capital", "publisher"] {
        save_title(&app, &admin, &countries, &["name", slug])
            .await
            .assert_invalid_messages(&[(
                "header.templates.0.title.1.property",
                &format!("errors.header_loop?names=The+{slug}"),
            )]);
    }
    assert!(
        EntityType::find_or_fail(countries.id)
            .await?
            .header
            .templates
            .is_empty()
    );

    // A subtitle is made of titles, never the other way around.
    app.put(format!("/entity-types/{}/header", countries.id))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [
            { "title": [{ "property": "name" }], "subtitle": [{ "property": "capital" }] },
        ] } }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_property_that_would_make_titles_loop_is_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let languages = entity_type("Languages", &[]).await?;
    let cities = entity_type("Cities", &[("country", &countries)]).await?;
    link(&countries, "related", &languages, 1).await?;
    save_title(&app, &admin, &cities, &["country"]).await.assert_redirect();
    save_title(&app, &admin, &countries, &["name", "related"])
        .await
        .assert_redirect();

    let form = fields(&countries, |field| {
        if field["slug"] == "related" {
            field["entity_type_id"] = json!(cities.id);
        }
    })
    .await?;
    save_properties(&app, &admin, &countries, form)
        .await
        .assert_invalid_messages(&[("properties.1.entity_type_id", "errors.header_loop?names=The+related")]);
    assert_eq!(
        property(&countries, "related").await?.linked_entity_type_id,
        Some(languages.id)
    );

    Ok(())
}

#[laravel::test]
async fn a_type_that_links_to_itself_shows_it_everywhere_but_in_its_header(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let publishers = entity_type("Publishers", &[]).await?;
    link(&publishers, "parent", &publishers, 1).await?;
    for zone in ["title", "subtitle"] {
        let mut template = json!({ "title": [{ "property": "name" }], "subtitle": [] });
        template[zone]
            .as_array_mut()
            .expect("a zone")
            .push(json!({ "property": "parent" }));
        let position = template[zone].as_array().map_or(0, |entries| entries.len() - 1);
        app.put(format!("/entity-types/{}/header", publishers.id))
            .acting_as(&admin)
            .json(json!({ "header": { "subtitle_position": "below", "templates": [template] } }))
            .await
            .assert_invalid_messages(&[(
                &format!("header.templates.0.{zone}.{position}.property"),
                "errors.header_own_type?names=The+parent",
            )]);
    }

    let name = property(&publishers, "name").await?;
    app.put(format!("/entity-types/{}/layout", publishers.id))
        .acting_as(&admin)
        .json(json!({ "layout": { "list": ["parent"], "fields": { "parent": [{ "property": name.id }] } } }))
        .await
        .assert_redirect_to("/entity-types");
    assert!(EntityType::find_or_fail(publishers.id).await?.layout.is_some());

    // Its header can already show the property when it starts linking to its own type.
    let countries = entity_type("Countries", &[]).await?;
    link(&publishers, "country", &countries, 2).await?;
    save_title(&app, &admin, &publishers, &["name", "country"])
        .await
        .assert_redirect();
    let form = fields(&publishers, |field| {
        if field["slug"] == "country" {
            field["entity_type_id"] = json!(publishers.id);
        }
    })
    .await?;
    save_properties(&app, &admin, &publishers, form).await.assert_redirect();
    let header = EntityType::find_or_fail(publishers.id).await?.header;
    assert_eq!(header.templates[0].title.len(), 1);

    Ok(())
}

#[laravel::test]
async fn an_item_does_not_count_for_what_its_entities_link_to(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    for entity_type in [&countries, &publishers] {
        save_title(&app, &user, entity_type, &["name"]).await.assert_redirect();
    }
    let france = entity(&countries, json!({ "name": "France" })).await?;
    let gallimard = entity(&publishers, json!({ "name": "Gallimard", "country": [france.id] })).await?;
    let books = create!(ItemType::factory() { singular: "Book", plural: "Books", slug: "books" }).await?;
    let publisher = create!(books.properties() {
        label: "Publisher",
        slug: "publisher",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(publishers.id),
        position: 0,
    })
    .await?;
    create!(Item::factory() {
        user_id: user.id,
        item_type_id: books.id,
        values: PropertyValues::from([(publisher.id, json!([gallimard.id]))]),
    })
    .await?;

    for (page, entity, title, own_items) in [
        (
            "publishers",
            &gallimard,
            "Gallimard",
            json!({ gallimard.id.to_string(): 1 }),
        ),
        ("countries", &france, "France", json!({})),
    ] {
        let total = own_items.as_object().map_or(0, serde_json::Map::len);
        app.get(format!("/entities/{page}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("ownItemCounts", own_items);
        app.get(format!("/?entity={}", entity.id))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("items.total", total)
            .equals(&format!("linkedEntities.{}.title", entity.id), title);
    }

    Ok(())
}

#[laravel::test]
async fn an_entity_in_use_is_kept_and_its_users_counted_by_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    link(&countries, "neighbour", &countries, 1).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let authors = entity_type("Authors", &[]).await?;
    let publisher = create!(authors.properties() {
        label: "Publisher",
        slug: "publisher",
        kind: PropertyKind::Entity,
        required: false,
        linked_entity_type_id: Some(publishers.id),
        multiple: true,
        link_value: Some(LinkValue {
            label: Some("Country".into()),
            kind: PropertyKind::Entity,
            entity_type_id: Some(countries.id),
            required: false,
            rules: None,
        }),
        position: 1,
    })
    .await?;
    let france = entity(&countries, json!({ "name": "France" })).await?;
    let gallimard = entity(&publishers, json!({ "name": "Gallimard", "country": [france.id] })).await?;
    let grasset = entity(&publishers, json!({ "name": "Grasset", "country": [france.id] })).await?;
    let rows = json!([
        { "entity": gallimard.id, "value": france.id },
        { "entity": gallimard.id, "value": france.id },
    ]);
    let author = entity(&authors, json!({ "name": "Zola", "publisher": rows })).await?;
    let books = create!(ItemType::factory() { singular: "Book", plural: "Books", slug: "books" }).await?;
    let origin = create!(books.properties() {
        label: "Origin",
        slug: "origin",
        kind: PropertyKind::Entity,
        required: false,
        entity_type_id: Some(countries.id),
        position: 0,
    })
    .await?;
    let book = create!(Item::factory() {
        user_id: admin.id,
        item_type_id: books.id,
        values: PropertyValues::from([(origin.id, json!([france.id]))]),
    })
    .await?;
    let delete = |entity: &Entity| {
        app.delete(format!("/entities/{}", entity.id))
            .from("/entities/countries")
            .acting_as(&admin)
    };

    app.get("/entities/countries")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("itemCounts", json!({ france.id.to_string(): 1 }))
        .equals(
            "entityCounts",
            json!({ france.id.to_string(): { publishers.id.to_string(): 2, authors.id.to_string(): 1 } }),
        );
    delete(&france)
        .await
        .assert_invalid_messages(&[("entity", "errors.entity_in_use")]);

    // Each of its users is enough: an item, a link, then a value associated with another entity.
    book.delete().await?;
    delete(&france).await.assert_invalid(&["entity"]);
    for publisher in [&gallimard, &grasset] {
        update!(Entity::query().filter(Entity::id.eq(publisher.id)) { values: PropertyValues::new() }).await?;
    }
    delete(&france).await.assert_invalid(&["entity"]);
    update!(Entity::query().filter(Entity::id.eq(author.id)) {
        values: PropertyValues::from([(publisher.id, json!([gallimard.id]))]),
    })
    .await?;

    // A link to itself doesn't keep it.
    edit(
        &app,
        &admin,
        &france,
        json!({ "name": "France", "neighbour": [france.id] }),
    )
    .await?
    .assert_redirect();
    app.get("/entities/countries")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("entityCounts", json!({}));
    delete(&france).await.assert_redirect_to("/entities/countries");
    assert!(Entity::find(france.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn an_entity_type_that_another_links_to_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    link(&publishers, "parent", &publishers, 2).await?;
    let delete = |entity_type: &EntityType| {
        app.delete(format!("/entity-types/{}", entity_type.id))
            .acting_as(&admin)
    };

    delete(&countries)
        .await
        .assert_invalid_messages(&[("entity_type", "errors.entity_type_in_use")]);

    let orbit = entity(&publishers, json!({ "name": "Orbit" })).await?;
    edit(&app, &admin, &orbit, json!({ "name": "Orbit", "parent": [orbit.id] }))
        .await?
        .assert_redirect();
    delete(&publishers).await.assert_redirect_to("/entity-types");
    assert!(Entity::find(orbit.id).await?.is_none());
    delete(&countries).await.assert_redirect_to("/entity-types");

    Ok(())
}

#[laravel::test]
async fn the_values_of_entities_limit_what_their_property_becomes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let mut country = property(&publishers, "country").await?;
    update!(country {
        multiple: true,
        link_value: Some(LinkValue {
            label: Some("Since".into()),
            kind: PropertyKind::Number,
            entity_type_id: None,
            required: false,
            rules: None,
        }),
    })
    .await?;
    let (france, canada) = (
        entity(&countries, json!({ "name": "France" })).await?,
        entity(&countries, json!({ "name": "Canada" })).await?,
    );
    let rows = json!([{ "entity": france.id, "value": 1911 }, { "entity": canada.id }]);
    let gallimard = entity(&publishers, json!({ "name": "Gallimard", "country": rows })).await?;
    let save = async |change: Value, accepted: Value| -> laravel::Result<TestResponse> {
        let mut form = fields(&publishers, |field| {
            if field["slug"] == "country" {
                for (key, value) in change.as_object().expect("changes") {
                    field[key] = value.clone();
                }
            }
        })
        .await?;
        form["delete_values"] = accepted;

        Ok(save_properties(&app, &admin, &publishers, form).await)
    };
    let accepting = |count: u64| json!([{ "property": country.id, "count": count }]);

    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("severalValuesEntityCounts", json!({ country.id.to_string(): 1 }))
        .equals("linkValueEntityCounts", json!({ country.id.to_string(): 1 }));
    save(json!({ "entity_type_id": publishers.id }), json!([]))
        .await?
        .assert_invalid_messages(&[("properties.1.entity_type_id", "errors.property_in_use")]);
    save(json!({ "multiple": false }), accepting(1))
        .await?
        .assert_invalid_messages(&[("properties.1.multiple", "errors.property_has_several")]);
    save(json!({ "link_value": null }), json!([]))
        .await?
        .assert_invalid_messages(&[(&format!("link_values.{}", country.id), "1")]);

    entity(
        &publishers,
        json!({ "name": "Leméac", "country": [{ "entity": canada.id, "value": 1957 }] }),
    )
    .await?;
    save(json!({ "link_value": null }), accepting(1))
        .await?
        .assert_invalid_messages(&[(&format!("link_values.{}", country.id), "2")]);
    let unchanged = Entity::find_or_fail(gallimard.id).await?;
    assert_eq!(unchanged.values[&country.id][0]["value"], 1911);

    save(json!({ "link_value": null }), accepting(2))
        .await?
        .assert_redirect_to("/entity-types");
    let saved = Entity::find_or_fail(gallimard.id).await?;
    assert_eq!(saved.values[&country.id], json!([france.id, canada.id]));
    assert_eq!(last_activity().await?.properties["values_deleted"], 2);

    Ok(())
}

#[laravel::test]
async fn a_field_that_goes_leaves_the_other_entity_types_and_their_titles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let code = create!(countries.properties() {
        label: "Code",
        slug: "code",
        kind: PropertyKind::Text,
        required: false,
        position: 1,
    })
    .await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    let imprints = entity_type("Imprints", &[("publisher", &publishers)]).await?;
    save_title(&app, &admin, &countries, &["name"]).await.assert_redirect();
    save_title(&app, &admin, &imprints, &["publisher"])
        .await
        .assert_redirect();
    let by_code = json!([{ "property": code.id }]);
    app.put(format!("/entity-types/{}/header", publishers.id))
        .acting_as(&admin)
        .json(header(json!([{ "property": "country", "fields": by_code }])))
        .await
        .assert_redirect();
    app.put(format!("/entity-types/{}/layout", publishers.id))
        .acting_as(&admin)
        .json(json!({ "layout": { "list": ["country"], "fields": { "country": by_code } } }))
        .await
        .assert_redirect();
    let france = entity(&countries, json!({ "name": "France", "code": "FR" })).await?;
    let publisher = entity(&publishers, json!({ "country": [france.id] })).await?;
    let imprint = entity(&imprints, json!({ "publisher": [publisher.id] })).await?;
    assert_eq!(title(&imprint).await?.as_deref(), Some("FR"));
    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("showingTypes", json!({ code.id.to_string(): ["Publishers"] }));

    let mut form = fields(&countries, |_| ()).await?;
    form["properties"].as_array_mut().expect("a list").pop();
    // Values keep a property from being deleted: this one is no longer used, but still shown.
    update!(Entity::query().filter(Entity::id.eq(france.id)) {
        values: PropertyValues::from([(property(&countries, "name").await?.id, json!("France"))]),
    })
    .await?;
    save_properties(&app, &admin, &countries, form.clone())
        .await
        .assert_invalid_messages(&[(&format!("shown_fields.{}", code.id), "errors.property_in_other_types")]);

    form["remove_fields"] = json!([code.id]);
    save_properties(&app, &admin, &countries, form).await.assert_redirect();
    let saved = EntityType::find_or_fail(publishers.id).await?;
    assert!(saved.header.templates[0].title[0].fields.is_empty());
    assert!(saved.layout.expect("a layout").fields.is_empty());
    for entity in [&publisher, &imprint] {
        assert_eq!(title(entity).await?.as_deref(), Some("France"));
    }

    Ok(())
}

#[laravel::test]
async fn the_log_keeps_the_titles_of_the_linked_entities(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let countries = entity_type("Countries", &[]).await?;
    let publishers = entity_type("Publishers", &[("country", &countries)]).await?;
    save_title(&app, &admin, &countries, &["name"]).await.assert_redirect();
    let france = entity(&countries, json!({ "name": "France" })).await?;
    let canada = entity(&countries, json!({ "name": "Canada" })).await?;
    let publisher = entity(&publishers, json!({ "name": "Orbit", "country": [france.id] })).await?;
    let name = |title: &str| json!({ "title": title, "singular": "Countrie" });

    edit(
        &app,
        &admin,
        &publisher,
        json!({ "name": "Orbit", "country": [canada.id] }),
    )
    .await?
    .assert_redirect();
    let updated: Activity = last_activity().await?;
    assert_eq!(
        updated.properties["entities"],
        json!({ france.id.to_string(): name("France"), canada.id.to_string(): name("Canada") })
    );

    app.delete(format!("/entities/{}", publisher.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let deleted = last_activity().await?;
    assert_eq!(deleted.event.as_deref(), Some("deleted"));
    assert_eq!(
        deleted.properties["entities"],
        json!({ canada.id.to_string(): name("Canada") })
    );

    Ok(())
}
