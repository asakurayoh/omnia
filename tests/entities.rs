use app::models::{
    Entity, EntityType, EntityTypeProperty, Gender, Header, HeaderEntry, HeaderTemplate, Heading, LinkedEntities,
    LogName, PropertyKind, User,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;

/// A type with the properties Name (text, required), Nationality (text), Birth year (number) and Biography (long text),
/// titled by the name, with the nationality as the subtitle when there is one.
async fn entity_type(
    (singular, plural, slug): (&str, &str, &str),
    position: i32,
) -> laravel::Result<(EntityType, Vec<EntityTypeProperty>)> {
    let mut entity_type = create!(EntityType::factory() { singular, plural, slug, position }).await?;

    let mut properties = Vec::new();
    for (position, (label, slug, kind, required)) in (0..).zip([
        ("Name", "name", PropertyKind::Text, true),
        ("Nationality", "nationality", PropertyKind::Text, false),
        ("Birth year", "birth-year", PropertyKind::Number, false),
        ("Biography", "biography", PropertyKind::LongText, false),
    ]) {
        properties.push(create!(entity_type.properties() { label, slug, kind, required, position }).await?);
    }

    let header = Header {
        templates: vec![
            template(&properties[0], Some(&properties[1])),
            template(&properties[0], None),
        ],
        ..Header::default()
    };
    update!(entity_type { header }).await?;

    Ok((entity_type, properties))
}

async fn authors() -> laravel::Result<(EntityType, Vec<EntityTypeProperty>)> {
    entity_type(("Author", "Authors", "authors"), 0).await
}

fn template(title: &EntityTypeProperty, subtitle: Option<&EntityTypeProperty>) -> HeaderTemplate {
    let entry = |property: &EntityTypeProperty| HeaderEntry {
        property: property.id,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
        fields: vec![],
    };

    HeaderTemplate {
        title: vec![entry(title)],
        subtitle: subtitle.map(entry).into_iter().collect(),
    }
}

/// An entity with its values by property, in the order of the type's, titled as `actions::entities` would.
async fn entity(
    entity_type: &EntityType,
    properties: &[EntityTypeProperty],
    values: &[Value],
) -> laravel::Result<Entity> {
    let values = values_of(properties, values);
    let values: app::models::PropertyValues = serde_json::from_value(values)?;
    let Heading { title, subtitle } = entity_type.header.heading(&values, &LinkedEntities::new());

    let sort_title = title
        .clone()
        .map(|title| [title].into_iter().chain(subtitle).collect::<Vec<_>>().join("\t"));

    create!(Entity::factory() { entity_type_id: entity_type.id, values, title, sort_title }).await
}

/// Entities with only a name.
async fn named(
    entity_type: &EntityType,
    properties: &[EntityTypeProperty],
    names: &[&str],
) -> laravel::Result<Vec<Entity>> {
    let mut entities = Vec::with_capacity(names.len());
    for name in names {
        entities.push(entity(entity_type, properties, &[json!(name)]).await?);
    }

    Ok(entities)
}

/// The values a form sends, by property, leaving out the `null` ones.
fn values_of(properties: &[EntityTypeProperty], values: &[Value]) -> Value {
    Value::Object(
        properties
            .iter()
            .zip(values)
            .filter(|(_, value)| !value.is_null())
            .map(|(property, value)| (property.id.to_string(), value.clone()))
            .collect(),
    )
}

/// The title of every entity, in the order of the list.
async fn titles() -> laravel::Result<Vec<Option<String>>> {
    Ok(Entity::query()
        .order_by(Entity::title)
        .order_by(Entity::id)
        .get()
        .await?
        .into_iter()
        .map(|entity| entity.title)
        .collect())
}

#[laravel::test]
async fn the_page_of_a_type_shows_its_entities_in_alphabetical_order(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, properties) = authors().await?;
    let (publishers, others) = entity_type(("Publisher", "Publishers", "publishers"), 1).await?;
    let name = properties[0].id.to_string();
    // A required name can still be missing, when the property became required later.
    entity(&authors, &properties, &[Value::Null, json!("French")]).await?;
    named(
        &authors,
        &properties,
        &["Frank Herbert", "émile Zola", "Ernest Hemingway", "Zoé"],
    )
    .await?;
    named(&publishers, &others, &["Chilton Books"]).await?;

    app.get("/entities/authors")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Entities/Index")
        .equals("entityType.plural", "Authors")
        .has_count("entityType.properties", 4)
        .equals("entityType.properties.0.slug", "name")
        .equals("entities.last_page", 1)
        .satisfies("entities.data", move |shown: Vec<Value>| {
            let names: Vec<_> = shown.iter().map(|entity| entity["values"][&name].as_str()).collect();

            names
                == [
                    Some("émile Zola"),
                    Some("Ernest Hemingway"),
                    Some("Frank Herbert"),
                    Some("Zoé"),
                    None,
                ]
        });

    Ok(())
}

#[laravel::test]
async fn an_unknown_type_is_not_found_and_visitors_sign_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    authors().await?;

    app.get("/entities/singers").acting_as(&user).await.assert_not_found();
    app.get("/entities/authors").await.assert_redirect_to("/login");
    app.post("/entities").json(json!({})).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn a_type_shows_30_entities_per_page_in_order_across_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, properties) = authors().await?;
    let name = properties[0].id.to_string();
    let names: Vec<String> = (0..61).map(|number| format!("Author {number:02}")).collect();
    let shuffled: Vec<&str> = (0..61).map(|index| names[index * 7 % 61].as_str()).collect();
    named(&authors, &properties, &shuffled).await?;

    for (page, expected) in (1..).zip(names.chunks(30)) {
        let (name, expected) = (name.clone(), expected.to_vec());
        app.get(format!("/entities/authors?page={page}"))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("entities.current_page", page)
            .equals("entities.last_page", 3)
            .satisfies("entities.data", move |shown: Vec<Value>| {
                shown
                    .iter()
                    .map(|entity| entity["values"][&name].as_str())
                    .eq(expected.iter().map(|name| Some(name.as_str())))
            });
    }
    app.get("/entities/authors?page=9")
        .acting_as(&user)
        .await
        .assert_redirect_to("/entities/authors?sort=title&direction=asc&page=3");

    Ok(())
}

#[laravel::test]
async fn any_user_adds_an_entity_and_lands_on_its_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, properties) = authors().await?;
    let add = |name: &str| {
        app.post("/entities")
            .acting_as(&user)
            .json(json!({
                "entity_type_id": authors.id,
                "values": values_of(&properties, &[json!(name), json!("  "), json!(0)]),
            }))
            .header("Accept", "text/html")
    };

    add("Frank Herbert").await.assert_redirect_to("/entities/authors");
    let added = Entity::query().first_or_fail().await?;
    assert_eq!(added.entity_type_id, authors.id);
    assert_eq!(added.title.as_deref(), Some("Frank Herbert"));
    assert_eq!(
        serde_json::to_value(&*added.values)?,
        json!({ properties[0].id.to_string(): "Frank Herbert", properties[2].id.to_string(): 0 })
    );

    let names: Vec<String> = (0..60).map(|number| format!("Author {number:02}")).collect();
    named(
        &authors,
        &properties,
        &names.iter().map(String::as_str).collect::<Vec<_>>(),
    )
    .await?;
    add("Author 29 bis")
        .await
        .assert_redirect_to("/entities/authors?page=2");
    add("Aaron").await.assert_redirect_to("/entities/authors");
    add("Zola").await.assert_redirect_to("/entities/authors?page=3");

    Ok(())
}

#[laravel::test]
async fn the_page_learns_which_entity_was_just_added(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, properties) = authors().await?;
    let name = properties[0].id.to_string();

    let response = app
        .post("/entities")
        .acting_as(&user)
        .json(json!({ "entity_type_id": authors.id, "values": { &name: "Frank Herbert" } }))
        .header("Accept", "text/html")
        .follow_redirects()
        .await;
    let added = Entity::query().first_or_fail().await?;
    response
        .assert_inertia()
        .flash("added.id", added.id)
        .flash("added.entity_type_id", authors.id)
        .flash(&format!("added.values.{name}"), "Frank Herbert")
        .flash("added.image", Value::Null)
        .missing_flash("added.entity_type");

    Ok(())
}

#[laravel::test]
async fn values_are_checked_against_their_property(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, properties) = authors().await?;
    let field = |index: usize| format!("values.{}", properties[index].id);

    app.post("/entities")
        .acting_as(&user)
        .json(json!({
            "entity_type_id": authors.id,
            "values": values_of(&properties, &[json!(" "), json!("A".repeat(256)), json!(19.5), json!(true)]),
        }))
        .await
        .assert_invalid_messages(&[
            (field(0).as_str(), "errors.required"),
            (field(1).as_str(), "errors.too_long"),
            (field(2).as_str(), "errors.whole_number"),
            (field(3).as_str(), "errors.invalid"),
        ]);
    app.post("/entities")
        .acting_as(&user)
        .json(json!({ "entity_type_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV", "values": {} }))
        .await
        .assert_invalid_messages(&[("entity_type_id", "errors.invalid")]);
    assert_eq!(Entity::query().count().await?, 0);

    let frank = entity(&authors, &properties, &[json!("Frank Herbert")]).await?;
    app.put(format!("/entities/{}", frank.id))
        .acting_as(&user)
        .json(json!({ "values": {} }))
        .await
        .assert_invalid_messages(&[(field(0).as_str(), "errors.required")]);

    Ok(())
}

#[laravel::test]
async fn any_user_edits_an_entity_and_stays_on_the_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, properties) = authors().await?;
    let frank = entity(&authors, &properties, &[json!("Frank"), json!("American"), json!(1920)]).await?;

    app.put(format!("/entities/{}", frank.id))
        .from("/entities/authors?page=2")
        .acting_as(&user)
        .json(json!({ "values": values_of(&properties, &[json!("Frank Herbert"), Value::Null, json!(1921)]) }))
        .await
        .assert_redirect_to("/entities/authors?page=2");

    let edited = Entity::find_or_fail(frank.id).await?;
    assert_eq!(edited.title.as_deref(), Some("Frank Herbert"));
    assert_eq!(
        serde_json::to_value(&*edited.values)?,
        json!({ properties[0].id.to_string(): "Frank Herbert", properties[2].id.to_string(): 1921 })
    );

    Ok(())
}

#[laravel::test]
async fn only_those_who_manage_entity_types_delete_an_entity(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let (authors, properties) = authors().await?;
    let names: Vec<String> = (0..31).map(|number| format!("Author {number:02}")).collect();
    let entities = named(
        &authors,
        &properties,
        &names.iter().map(String::as_str).collect::<Vec<_>>(),
    )
    .await?;
    let path = format!("/entities/{}", entities[30].id);

    app.delete(&path).acting_as(&user).await.assert_forbidden();
    assert_eq!(Entity::query().count().await?, 31);

    // It was the only one of the second page, which goes with it.
    app.delete(&path)
        .from("/entities/authors?page=2")
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("entities.current_page", 1)
        .has_count("entities.data", 30);

    Ok(())
}

#[laravel::test]
async fn a_title_that_already_exists_is_saved_only_once_accepted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, properties) = authors().await?;
    let (publishers, others) = entity_type(("Publisher", "Publishers", "publishers"), 1).await?;
    named(&authors, &properties, &["Émile Zola"]).await?;
    let add = |entity_type: &EntityType, properties: &[EntityTypeProperty], name: &str, accept: bool| {
        app.post("/entities")
            .acting_as(&user)
            .json(json!({
                "entity_type_id": entity_type.id,
                "values": values_of(properties, &[json!(name), json!("French")]),
                "accept_duplicate": accept,
            }))
            .header("Accept", "text/html")
    };

    for name in ["Émile Zola", "emile  zola", "EMILE\u{a0} ZOLA"] {
        add(&authors, &properties, name, false)
            .await
            .assert_invalid_messages(&[("duplicate", "Émile Zola")]);
    }
    assert_eq!(Entity::query().count().await?, 1);

    add(&authors, &properties, "Émile Zolas", false)
        .await
        .assert_redirect_to("/entities/authors");
    add(&publishers, &others, "Émile Zola", false)
        .await
        .assert_redirect_to("/entities/publishers");
    add(&authors, &properties, "emile  zola", true)
        .await
        .assert_redirect_to("/entities/authors");
    assert_eq!(Entity::query().count().await?, 4);

    Ok(())
}

#[laravel::test]
async fn editing_asks_about_a_duplicate_only_when_the_title_changes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, properties) = authors().await?;
    let zolas = named(&authors, &properties, &["Zola", "Zola", "Émile Zola"]).await?;
    let edit = |entity: &Entity, values: &[Value], accept: bool| {
        app.put(format!("/entities/{}", entity.id))
            .from("/entities/authors")
            .acting_as(&user)
            .json(json!({ "values": values_of(&properties, values), "accept_duplicate": accept }))
    };

    edit(&zolas[0], &[json!("Zola"), json!("French")], false)
        .await
        .assert_redirect_to("/entities/authors");
    // Its own title, in another case, is no duplicate.
    edit(&zolas[2], &[json!("émile zola")], false)
        .await
        .assert_redirect_to("/entities/authors");
    edit(&zolas[2], &[json!("zola")], false)
        .await
        .assert_invalid_messages(&[("duplicate", "Zola")]);
    assert_eq!(
        Entity::find_or_fail(zolas[2].id).await?.title.as_deref(),
        Some("émile zola")
    );
    edit(&zolas[2], &[json!("zola")], true)
        .await
        .assert_redirect_to("/entities/authors");
    assert_eq!(Entity::find_or_fail(zolas[2].id).await?.title.as_deref(), Some("zola"));

    Ok(())
}

#[laravel::test]
async fn untitled_entities_are_never_duplicates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (authors, mut properties) = authors().await?;
    let name = &mut properties[0];
    update!(name { required: false }).await?;

    for _ in 0..2 {
        app.post("/entities")
            .acting_as(&user)
            .json(json!({
                "entity_type_id": authors.id,
                "values": values_of(&properties, &[Value::Null, json!("French")]),
            }))
            .header("Accept", "text/html")
            .await
            .assert_redirect_to("/entities/authors");
    }
    assert_eq!(titles().await?, [None, None]);

    Ok(())
}

#[laravel::test]
async fn changing_the_header_gives_the_entities_their_new_titles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (authors, properties) = authors().await?;
    entity(&authors, &properties, &[json!("Frank Herbert"), json!("American")]).await?;
    entity(&authors, &properties, &[json!("Émile Zola"), json!("French")]).await?;
    entity(&authors, &properties, &[json!("Agatha Christie")]).await?;
    assert_eq!(
        titles().await?,
        [
            Some("Agatha Christie".into()),
            Some("Émile Zola".into()),
            Some("Frank Herbert".into())
        ]
    );

    app.put(format!("/entity-types/{}/header", authors.id))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [
            { "title": [{ "property": "nationality" }, { "property": "name", "prefix": "– " }], "subtitle": [] },
        ] } }))
        .await
        .assert_redirect_to("/entity-types");

    assert_eq!(
        titles().await?,
        [
            Some("American – Frank Herbert".into()),
            Some("French – Émile Zola".into()),
            None
        ]
    );
    let entries = Activity::query().filter(Activity::log_name.eq(LogName::Entities.as_str()));
    let (created, updated) = (
        entries.clone().filter(Activity::event.eq("created")),
        entries.filter(Activity::event.eq("updated")),
    );
    assert_eq!((created.count().await?, updated.count().await?), (3, 0));

    Ok(())
}

#[laravel::test]
async fn deleting_a_header_property_gives_the_entities_their_new_titles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (mut authors, properties) = authors().await?;
    // Nobody has a birth year yet, so nobody has a title.
    let mut header = authors.header.clone();
    header.templates = vec![template(&properties[0], Some(&properties[2]))];
    update!(authors { header }).await?;
    named(&authors, &properties, &["Frank Herbert"]).await?;
    assert_eq!(titles().await?, [None]);

    let kept = |property: &EntityTypeProperty| json!({ "id": property.id, "label": property.label, "slug": property.slug, "kind": property.kind, "required": property.required });
    app.put(format!("/entity-types/{}/properties", authors.id))
        .acting_as(&admin)
        .json(json!({ "properties": [kept(&properties[0]), kept(&properties[1]), kept(&properties[3])] }))
        .await
        .assert_redirect_to("/entity-types");

    assert_eq!(titles().await?, [Some("Frank Herbert".into())]);

    Ok(())
}

#[laravel::test]
async fn a_property_that_entities_use_keeps_its_kind_and_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (authors, properties) = authors().await?;
    entity(
        &authors,
        &properties,
        &[json!("Frank Herbert"), Value::Null, json!(1920)],
    )
    .await?;
    entity(&authors, &properties, &[json!("Isaac Asimov")]).await?;

    app.get("/entity-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("entityTypes.0.entities_count", 2)
        .equals(&format!("propertyEntityCounts.{}", properties[0].id), 2)
        .equals(&format!("propertyEntityCounts.{}", properties[2].id), 1)
        .missing(&format!("propertyEntityCounts.{}", properties[1].id));

    let field = |property: &EntityTypeProperty, kind: PropertyKind| json!({ "id": property.id, "label": property.label, "slug": property.slug, "kind": kind, "required": property.required });
    let path = format!("/entity-types/{}/properties", authors.id);
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [field(&properties[0], PropertyKind::Text)] }))
        .await
        .assert_invalid_messages(&[("properties", "errors.property_in_use")]);
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [
            field(&properties[0], PropertyKind::Text),
            field(&properties[2], PropertyKind::Text),
        ] }))
        .await
        .assert_invalid_messages(&[("properties.1.kind", "errors.property_in_use")]);

    // Nationality and Biography are used by nobody: one goes, the other becomes a yes/no.
    app.put(&path)
        .acting_as(&admin)
        .json(json!({ "properties": [
            field(&properties[0], PropertyKind::Text),
            field(&properties[2], PropertyKind::Number),
            field(&properties[3], PropertyKind::Boolean),
        ] }))
        .await
        .assert_redirect_to("/entity-types");

    Ok(())
}

#[laravel::test]
async fn deleting_a_type_deletes_its_entities_and_logs_their_number(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (authors, properties) = authors().await?;
    let (publishers, others) = entity_type(("Publisher", "Publishers", "publishers"), 1).await?;
    named(&authors, &properties, &["Frank Herbert", "Isaac Asimov"]).await?;
    named(&publishers, &others, &["Chilton Books"]).await?;

    app.delete(format!("/entity-types/{}", authors.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entity-types");

    assert_eq!(titles().await?, [Some("Chilton Books".into())]);
    let entry = Activity::query().order_by(Activity::id.desc()).first_or_fail().await?;
    assert_eq!(entry.subject_type.as_deref(), Some("entity_type"));
    assert_eq!(entry.event.as_deref(), Some("deleted"));
    assert_eq!(entry.properties["entities"], json!(2));

    Ok(())
}

#[laravel::test]
async fn the_entities_page_lists_the_types_in_their_order_with_their_numbers_of_entities(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    entity_type(("Studio", "Studios", "studios"), 2).await?;
    let (publishers, others) = entity_type(("Publisher", "Publishers", "publishers"), 1).await?;
    let (authors, properties) = authors().await?;
    named(&authors, &properties, &["Frank Herbert", "Isaac Asimov"]).await?;
    named(&publishers, &others, &["Chilton Books"]).await?;

    app.get("/entities")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("EntityLists/Index")
        .has_count("entityTypes", 3)
        .equals("entityTypes.0.slug", "authors")
        .equals("entityTypes.0.entities_count", 2)
        .equals("entityTypes.1.slug", "publishers")
        .equals("entityTypes.1.entities_count", 1)
        .equals("entityTypes.2.slug", "studios")
        .equals("entityTypes.2.entities_count", 0);

    Ok(())
}

#[laravel::test]
async fn visitors_sign_in_before_the_entities_page(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.get("/entities").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn every_page_tells_signed_in_users_whether_an_entity_type_exists(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/entities")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("entityTypes", 0)
        .equals("hasEntityTypes", false);

    authors().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("hasEntityTypes", true);

    Ok(())
}

#[laravel::test]
async fn visitors_are_not_told_that_an_entity_type_exists(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    authors().await?;

    app.get("/login").await.assert_inertia().equals("hasEntityTypes", false);

    Ok(())
}

#[laravel::test]
async fn adding_editing_and_deleting_an_entity_are_logged(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (authors, properties) = authors().await?;
    let name = properties[0].id.to_string();

    app.post("/entities")
        .acting_as(&admin)
        .json(json!({ "entity_type_id": authors.id, "values": { &name: "Frank" } }))
        .header("Accept", "text/html")
        .await
        .assert_redirect_to("/entities/authors");
    let path = format!("/entities/{}", Entity::query().first_or_fail().await?.id);
    app.put(&path)
        .from("/entities/authors")
        .acting_as(&admin)
        .json(json!({ "values": { &name: "Frank Herbert" } }))
        .await
        .assert_redirect_to("/entities/authors");
    app.delete(&path)
        .from("/entities/authors")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/entities/authors");

    let logged = Activity::query()
        .filter(Activity::log_name.eq(LogName::Entities.as_str()))
        .order_by(Activity::id)
        .get()
        .await?;
    let events: Vec<_> = logged.iter().filter_map(|activity| activity.event.as_deref()).collect();
    assert_eq!(events, ["created", "updated", "deleted"]);
    let titles: Vec<_> = logged
        .iter()
        .map(|activity| activity.properties["title"].clone())
        .collect();
    assert_eq!(titles, ["Frank", "Frank Herbert", "Frank Herbert"]);
    for activity in &logged {
        assert_eq!(activity.subject_type.as_deref(), Some("entity"));
        assert_eq!(activity.causer_id.as_deref(), Some(admin.id.to_string().as_str()));
        assert_eq!(activity.properties["entity_type_id"], json!(authors.id));
        assert_eq!(activity.properties["singular"], json!("Author"));
        assert_eq!(activity.properties["gender"], json!(Gender::Masculine));
        assert_eq!(activity.properties["labels"][&name], json!("Name"));
    }
    assert_eq!(
        logged[1].attribute_changes,
        json!({
            "old": { "values": { &name: "Frank" } },
            "attributes": { "values": { &name: "Frank Herbert" } },
        })
    );

    app.get("/activity-log?log=entities")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("filters.log", "entities")
        .has_count("entries.data", 3);

    Ok(())
}
