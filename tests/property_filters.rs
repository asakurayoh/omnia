//! The filters of the pages of item types and entity types, one per filterable property, and how that of a number
//! starts.

use app::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, LinkValue, NumberFilter, PropertyKind,
    PropertyRules, PropertyValues, SharedProperty, TextFormat, TypeProperty, User,
};
use app::testing::last_activity;
use laravel::Application;
use laravel::db::{self, col};
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The label, the slug and the kind of a property for each kind, and an ISBN, whose text has a format.
const PROPERTIES: [(&str, PropertyKind); 8] = [
    ("title", PropertyKind::Text),
    ("summary", PropertyKind::LongText),
    ("year", PropertyKind::Number),
    ("read", PropertyKind::Boolean),
    ("site", PropertyKind::Url),
    ("author", PropertyKind::Entity),
    ("isbn", PropertyKind::Text),
    ("bought", PropertyKind::Date),
];

fn isbn(slug: &str) -> Option<PropertyRules> {
    (slug == "isbn").then(|| PropertyRules {
        format: Some(TextFormat::Isbn),
        ..PropertyRules::default()
    })
}

/// What each author wrote, or did, in a book.
fn role(kind: PropertyKind) -> Option<LinkValue> {
    (kind == PropertyKind::Entity).then(|| LinkValue {
        label: Some("Role".into()),
        kind: PropertyKind::Text,
        entity_type_id: None,
        required: false,
        rules: None,
    })
}

async fn authors() -> laravel::Result<EntityType> {
    create!(EntityType::factory() { slug: "authors" }).await
}

async fn author(authors: &EntityType, name: &str) -> laravel::Result<Entity> {
    create!(Entity::factory() { entity_type_id: authors.id, title: Some(name.to_owned()) }).await
}

/// Books as an item type, with a filterable property for each of `PROPERTIES`.
async fn books(authors: &EntityType) -> laravel::Result<(ItemType, Vec<ItemTypeProperty>)> {
    let books = create!(ItemType::factory() { slug: "books" }).await?;
    let mut properties = Vec::new();
    for (position, (slug, kind)) in (0..).zip(PROPERTIES) {
        properties.push(
            create!(books.properties() {
                label: slug,
                slug,
                kind,
                required: false,
                entity_type_id: (kind == PropertyKind::Entity).then_some(authors.id),
                multiple: kind == PropertyKind::Entity,
                link_value: role(kind),
                rules: isbn(slug),
                filterable: true,
                position,
            })
            .await?,
        );
    }

    Ok((books, properties))
}

/// The same as an entity type.
async fn works(authors: &EntityType) -> laravel::Result<(EntityType, Vec<EntityTypeProperty>)> {
    let works = create!(EntityType::factory() { slug: "works" }).await?;
    let mut properties = Vec::new();
    for (position, (slug, kind)) in (0..).zip(PROPERTIES) {
        properties.push(
            create!(works.properties() {
                label: slug,
                slug,
                kind,
                required: false,
                linked_entity_type_id: (kind == PropertyKind::Entity).then_some(authors.id),
                multiple: kind == PropertyKind::Entity,
                link_value: role(kind),
                rules: isbn(slug),
                filterable: true,
                position,
            })
            .await?,
        );
    }

    Ok((works, properties))
}

/// Stored values, from values by slug.
fn values(properties: &[impl TypeProperty], by_slug: &Value) -> PropertyValues {
    by_slug
        .as_object()
        .expect("values by slug")
        .iter()
        .map(|(slug, value)| {
            let property = properties.iter().find(|property| property.slug() == slug);
            (property.expect("a property with this slug").id(), value.clone())
        })
        .collect()
}

async fn item(user: &User, item_type: &ItemType, values: PropertyValues) -> laravel::Result<Item> {
    create!(Item::factory() { user_id: user.id, item_type_id: item_type.id, values }).await
}

/// The titles that the page at `path` lists, in alphabetical order.
async fn titles(app: &Application, user: &User, path: &str, title: Ulid) -> Vec<String> {
    let response = app.get(path).acting_as(user).await;
    let page = response.assert_ok().assert_inertia();
    let list = if path.starts_with("/entities") {
        "entities"
    } else {
        "items"
    };
    let records = page.prop(list).expect("a list")["data"].clone();
    let mut titles: Vec<String> = records
        .as_array()
        .expect("a page of records")
        .iter()
        .map(|record| {
            record["values"][title.to_string()]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    titles.sort();

    titles
}

#[laravel::test]
async fn each_kind_of_property_has_its_filter_on_items_and_entities(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let elisabeth = author(&authors, "Élisabeth Vonarburg").await?.id;
    let frank = author(&authors, "Frank Herbert").await?.id;
    let (books, item_properties) = books(&authors).await?;
    let (works, entity_properties) = works(&authors).await?;
    for record in [
        json!({
            "title": "Chroniques du Pays des Mères", "summary": "Une utopie\nféministe", "year": 1992, "read": true,
            "author": [elisabeth], "site": { "url": "https://example.com/dune" }, "isbn": "9782070368228",
        }),
        json!({
            "title": "Dune", "summary": "100% sand_worms", "year": 1965, "read": false,
            "author": [{ "entity": frank, "value": "Writer" }], "isbn": "0-306-40615-X",
        }),
        json!({
            "title": r"Back\slash", "summary": "1000 sandXworms", "year": 2000,
            "author": [{ "entity": frank }, { "entity": elisabeth, "value": "Editor" }],
        }),
        // Nothing but a title, which matches no other filter.
        json!({ "title": "Untold" }),
        // A value that its kind no longer explains.
        json!({ "title": "Odd", "year": "1965", "read": "yes" }),
    ] {
        item(&user, &books, values(&item_properties, &record)).await?;
        create!(Entity::factory() { entity_type_id: works.id, values: values(&entity_properties, &record) }).await?;
    }

    let (mothers, back) = ("Chroniques du Pays des Mères", r"Back\slash");
    for (query, expected) in [
        // Texts, whatever the case and the accents.
        ("filters[title]=MERES".to_owned(), vec![mothers]),
        ("filters[title]=d%C3%BBn".into(), vec!["Dune"]),
        ("filters[summary]=feministe".into(), vec![mothers]),
        ("filters[summary]=0%25".into(), vec!["Dune"]),
        ("filters[summary]=sand_w".into(), vec!["Dune"]),
        (r"filters[title]=k%5Cs".into(), vec![back]),
        ("filters[title]=%27%20OR%201%3D1".into(), vec![]),
        // The digits of an ISBN, however they are written, or what was accepted despite the format.
        ("filters[isbn]=978-2-07".into(), vec![mothers]),
        ("filters[isbn]=97820".into(), vec![mothers]),
        ("filters[isbn]=0-306".into(), vec!["Dune"]),
        // Numbers, limits included.
        ("filters[year]=1965".into(), vec!["Dune"]),
        ("filters[year]=196".into(), vec![]),
        ("filters[year][from]=1992".into(), vec![back, mothers]),
        ("filters[year][to]=1992".into(), vec![mothers, "Dune"]),
        (
            "filters[year][from]=1965&filters[year][to]=1992".into(),
            vec![mothers, "Dune"],
        ),
        ("filters[year][from]=1993&filters[year][to]=1964".into(), vec![]),
        // Not set is neither.
        ("filters[read]=yes".into(), vec![mothers]),
        ("filters[read]=no".into(), vec!["Dune"]),
        // Links in both shapes.
        (format!("filters[author]={elisabeth}"), vec![back, mothers]),
        (format!("filters[author]={frank}"), vec![back, "Dune"]),
        // Every filter must match.
        (format!("filters[author]={frank}&filters[year][to]=1999"), vec!["Dune"]),
        (format!("filters[author]={frank}&filters[read]=yes"), vec![]),
    ] {
        let mut expected: Vec<_> = expected.into_iter().map(str::to_owned).collect();
        expected.sort();

        let items = titles(
            &app,
            &user,
            &format!("/collection/books?{query}"),
            item_properties[0].id,
        )
        .await;
        assert_eq!(items, expected, "items: {query}");
        let entities = titles(
            &app,
            &user,
            &format!("/entities/works?{query}"),
            entity_properties[0].id,
        )
        .await;
        assert_eq!(entities, expected, "entities: {query}");
    }

    Ok(())
}

#[laravel::test]
async fn every_property_can_be_empty_or_filled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let frank = author(&authors, "Frank Herbert").await?.id;
    let (books, item_properties) = books(&authors).await?;
    let (works, entity_properties) = works(&authors).await?;
    // Some were saved before their property was required.
    for property in &item_properties {
        let mut property = ItemTypeProperty::find_or_fail(property.id).await?;
        update!(property { required: true }).await?;
    }
    for record in [
        json!({
            "title": "Full", "summary": "Sand", "year": 1965, "read": true, "site": { "url": "https://example.com" },
            "author": [{ "entity": frank }], "isbn": "9782070368228", "bought": "2025-03",
        }),
        // Zero and no are values; a list without entities isn't.
        json!({ "title": "Zero", "year": 0, "read": false, "author": [] }),
        json!({ "title": "Bare" }),
    ] {
        item(&user, &books, values(&item_properties, &record)).await?;
        create!(Entity::factory() { entity_type_id: works.id, values: values(&entity_properties, &record) }).await?;
    }

    for (query, expected) in [
        ("filters[title][is]=empty", vec![]),
        ("filters[title][is]=filled", vec!["Bare", "Full", "Zero"]),
        ("filters[summary][is]=empty", vec!["Bare", "Zero"]),
        ("filters[summary][is]=filled", vec!["Full"]),
        ("filters[year][is]=empty", vec!["Bare"]),
        ("filters[year][is]=filled", vec!["Full", "Zero"]),
        ("filters[read][is]=empty", vec!["Bare"]),
        ("filters[site][is]=empty", vec!["Bare", "Zero"]),
        ("filters[site][is]=filled", vec!["Full"]),
        ("filters[author][is]=empty", vec!["Bare", "Zero"]),
        ("filters[author][is]=filled", vec!["Full"]),
        ("filters[bought][is]=empty", vec!["Bare", "Zero"]),
        ("filters[bought][is]=filled", vec!["Full"]),
        // With the other filters.
        ("filters[year][is]=filled&filters[site][is]=empty", vec!["Zero"]),
        ("filters[title]=bar&filters[read][is]=empty", vec!["Bare"]),
        ("filters[title]=full&filters[year][is]=empty", vec![]),
        // The word itself is a text to find.
        ("filters[title]=empty", vec![]),
    ] {
        for (path, title) in [
            ("/collection/books", item_properties[0].id),
            ("/entities/works", entity_properties[0].id),
        ] {
            let path = format!("{path}?{query}");
            assert_eq!(titles(&app, &user, &path, title).await, expected, "{path}");
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_filter_that_makes_no_sense_is_ignored(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = authors().await?;
    let (books, properties) = books(&authors).await?;
    let (works, _) = works(&authors).await?;
    let work = author(&works, "Not an author").await?.id;
    item(
        &user,
        &books,
        values(&properties, &json!({ "title": "Dune", "year": 1965 })),
    )
    .await?;
    let long = "a".repeat(256);

    for query in [
        "filters=dune".to_owned(),
        "filters[]=dune".into(),
        "filters[old-slug]=dune".into(),
        "filters[title]=".into(),
        "filters[title]=%20".into(),
        "filters[title]=a%00b".into(),
        "filters[title][]=a".into(),
        "filters[title][from]=a".into(),
        format!("filters[title]={long}"),
        "filters[year]=dune".into(),
        "filters[year]=1965.5".into(),
        "filters[year]=99999999999999999999".into(),
        "filters[year][from]=dune&filters[year][to]=".into(),
        "filters[year][]=1".into(),
        "filters[read]=maybe".into(),
        "filters[site]=example".into(),
        "filters[title][is]=maybe".into(),
        "filters[title][is][]=empty".into(),
        // A yes/no that has a value is one or the other.
        "filters[read][is]=filled".into(),
        "filters[author]=frank".into(),
        // An entity that is gone, and one of another type.
        format!("filters[author]={}", laravel::str::ulid()),
        format!("filters[author]={work}"),
    ] {
        app.get(format!("/collection/books?{query}"))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("filters", json!({}))
            .equals("items.total", 1);
    }

    // The rest of the address still counts, and so does the end that makes sense.
    app.get("/collection/books?filters[old]=x&filters[year][from]=x&filters[year][to]=1950")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters", json!({ "year": { "to": "1950" } }))
        .equals("items.total", 0);
    // Every item has no filter.
    app.get("/?filters[title]=nothing")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters", json!({}))
        .equals("items.total", 1);

    Ok(())
}

#[laravel::test]
async fn filters_never_show_the_items_of_others(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let authors = authors().await?;
    let frank = author(&authors, "Frank Herbert").await?.id;
    let (books, properties) = books(&authors).await?;
    let films = create!(ItemType::factory() { slug: "films" }).await?;
    let title = properties[0].id;
    for (owner, item_type, name) in [
        (&user, &books, "Mine"),
        (&other, &books, "Theirs"),
        (&user, &films, "A film"),
    ] {
        let record = json!({
            "title": name, "summary": "Sand", "year": 1965, "read": true, "author": [{ "entity": frank }],
            "isbn": "9782070368228",
        });
        item(owner, item_type, values(&properties, &record)).await?;
    }

    for query in [
        "filters[summary]=sand".to_owned(),
        "filters[isbn]=978".into(),
        "filters[year]=1965".into(),
        "filters[year][from]=1".into(),
        "filters[read]=yes".into(),
        format!("filters[author]={frank}"),
        "filters[bought][is]=empty".into(),
        "filters[year][is]=filled".into(),
    ] {
        let path = format!("/collection/books?{query}");
        assert_eq!(titles(&app, &user, &path, title).await, ["Mine"], "{query}");
    }

    Ok(())
}

#[laravel::test]
async fn the_filters_stay_from_page_to_page_and_after_an_edit(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;
    let authors = authors().await?;
    let frank = author(&authors, "Frank Herbert").await?.id;
    let (books, properties) = books(&authors).await?;
    let (works, work_properties) = works(&authors).await?;
    let dune = json!({ "title": "Dune & co", "year": 1965, "author": [frank] });
    let mut last = None;
    for _ in 0..31 {
        last = Some(item(&user, &books, values(&properties, &dune)).await?);
        create!(Entity::factory() { entity_type_id: works.id, values: values(&work_properties, &dune) }).await?;
    }
    item(&user, &books, PropertyValues::new()).await?;
    let last = last.expect("an item");

    let query = format!(
        "filters%5Btitle%5D=dune%20%26&filters%5Byear%5D%5Bfrom%5D=1960&filters%5Byear%5D%5Bto%5D=1969&\
         filters%5Bauthor%5D={frank}&filters%5Bisbn%5D%5Bis%5D=empty"
    );
    for (path, list, order) in [
        ("/collection/books", "items", "sort=created&direction=desc"),
        ("/entities/works", "entities", "sort=title&direction=asc"),
    ] {
        let first = app.get(format!("{path}?{query}")).acting_as(&user).await;
        let page = first.assert_inertia();
        page.equals(&format!("{list}.total"), 31)
            .equals(
                "filters",
                json!({
                    "title": "dune &", "year": { "from": "1960", "to": "1969" }, "author": frank,
                    "isbn": { "is": "empty" },
                }),
            )
            // The page names the entity it looks for.
            .equals(&format!("linkedEntities.{frank}.title"), "Frank Herbert");
        let next = page.prop(list).expect("a list")["next_page_url"]
            .as_str()
            .expect("a next page")
            .to_owned();

        app.get(app::testing::path_of(&next))
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals(&format!("{list}.current_page"), 2)
            .has_count(&format!("{list}.data"), 1);
        app.get(format!("{path}?{query}&page=9"))
            .acting_as(&user)
            .await
            .assert_redirect_to(format!("{path}?{query}&{order}&page=2"));
    }

    // The item no longer matches, and was alone on the last page.
    app.put(format!("/items/{}", last.id))
        .from(&format!("/collection/books?{query}&page=2"))
        .acting_as(&user)
        .json(json!({ "values": { properties[0].id.to_string(): "Foundation" } }))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("items.total", 30)
        .equals("items.current_page", 1)
        .equals("filters.title", "dune &");

    // Nothing matches: the entity still has its name.
    app.get(format!("/collection/books?filters[author]={frank}&filters[read]=yes"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("items.total", 0)
        .equals(&format!("linkedEntities.{frank}.title"), "Frank Herbert");

    Ok(())
}

#[laravel::test]
async fn a_number_or_a_date_says_how_its_filter_starts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    let (books, properties) = books(&authors).await?;
    let (works, work_properties) = works(&authors).await?;
    assert_eq!(properties[2].default_filter, NumberFilter::Exactly);

    for (path, year) in [
        (format!("/item-types/{}/properties", books.id), json!(properties[2])),
        (
            format!("/entity-types/{}/properties", works.id),
            json!(work_properties[2]),
        ),
    ] {
        let save = |changes: Value| {
            let mut year = year.clone();
            for (key, value) in changes.as_object().expect("changes") {
                year[key] = value.clone();
            }
            app.put(&path).acting_as(&admin).json(json!({ "properties": [year] }))
        };

        save(json!({ "default_filter": "around" }))
            .await
            .assert_invalid_messages(&[("properties.0.default_filter", "errors.invalid")]);
        save(json!({ "default_filter": "between" })).await.assert_redirect();
        assert_eq!(
            last_activity().await?.attribute_changes,
            json!({ "old": { "default_filter": "exactly" }, "attributes": { "default_filter": "between" } })
        );
        save(json!({ "default_filter": "between", "kind": "date" }))
            .await
            .assert_redirect();
        assert_eq!(
            last_activity().await?.attribute_changes["attributes"],
            json!({ "kind": "date" })
        );
        // Another kind has none.
        save(json!({ "default_filter": "between", "kind": "text" }))
            .await
            .assert_redirect();
        assert_eq!(
            last_activity().await?.attribute_changes["attributes"],
            json!({ "default_filter": "exactly", "kind": "text" })
        );
    }

    Ok(())
}

#[laravel::test]
async fn the_types_of_a_shared_number_have_the_same_default_filter(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (books, properties) = books(&authors().await?).await?;
    let shared = create!(SharedProperty {
        label: "Year",
        slug: "year",
        kind: PropertyKind::Number
    })
    .await?;
    let mut year = ItemTypeProperty::find_or_fail(properties[2].id).await?;
    update!(year {
        shared_property_id: Some(shared.id)
    })
    .await?;

    app.put(format!("/item-types/shared-properties/{}", shared.id))
        .acting_as(&admin)
        .json(json!({ "property": {
            "label": "Year", "slug": "year", "kind": "number", "default_filter": "between",
        } }))
        .await
        .assert_redirect();

    let year = ItemTypeProperty::find_or_fail(year.id).await?;
    assert_eq!(year.default_filter, NumberFilter::Between);
    assert_eq!(
        last_activity().await?.attribute_changes["attributes"],
        json!({ "default_filter": "between" })
    );

    // A type that starts using it, and one whose form dates from before, get it too.
    let films = ItemType::factory().create().await?;
    for (item_type, id) in [(&films, None), (&books, Some(year.id))] {
        app.put(format!("/item-types/{}/properties", item_type.id))
            .acting_as(&admin)
            .json(json!({ "properties": [
                { "id": id, "shared_property_id": shared.id, "default_filter": "exactly" },
            ] }))
            .await
            .assert_redirect();
        let saved = item_type.properties().first_or_fail().await?;
        assert_eq!(saved.default_filter, NumberFilter::Between);
    }

    Ok(())
}

/// A property for each of `PROPERTIES` as a form sends a new one, with these `changes`.
fn new_properties(authors: &EntityType, changes: &Value) -> Vec<Value> {
    PROPERTIES
        .iter()
        .map(|(slug, kind)| {
            let mut property = json!({ "label": slug, "slug": slug, "kind": kind });
            if *kind == PropertyKind::Entity {
                property["entity_type_id"] = json!(authors.id);
            }
            for (key, value) in changes.as_object().expect("changes") {
                property[key] = value.clone();
            }
            property
        })
        .collect()
}

#[laravel::test]
async fn a_new_property_is_filterable_as_its_kind_or_its_form_says(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;

    for (changes, expected) in [
        // Every kind but the long text and the web address.
        (json!({}), [true, false, true, true, false, true, true, true]),
        (json!({ "filterable": false }), [false; 8]),
        (json!({ "filterable": true }), [true; 8]),
    ] {
        let fields = new_properties(&authors, &changes);
        let books = ItemType::factory().create().await?;
        app.put(format!("/item-types/{}/properties", books.id))
            .acting_as(&admin)
            .json(json!({ "properties": fields }))
            .await
            .assert_redirect();
        let works = EntityType::factory().create().await?;
        app.put(format!("/entity-types/{}/properties", works.id))
            .acting_as(&admin)
            .json(json!({ "properties": fields }))
            .await
            .assert_redirect();
        for property in &fields {
            app.post("/item-types/shared-properties")
                .acting_as(&admin)
                .json(json!({ "property": property }))
                .await
                .assert_redirect();
        }

        let of_items = books.properties().order_by(ItemTypeProperty::position).get().await?;
        assert_eq!(of_items.iter().map(|one| one.filterable).collect::<Vec<_>>(), expected);
        let of_entities = works.properties().order_by(EntityTypeProperty::position).get().await?;
        assert_eq!(
            of_entities.iter().map(|one| one.filterable).collect::<Vec<_>>(),
            expected
        );
        let mut shared = SharedProperty::ordered().await?;
        let shared = shared.split_off(shared.len() - fields.len());
        assert_eq!(shared.iter().map(|one| one.filterable).collect::<Vec<_>>(), expected);
    }

    Ok(())
}

#[laravel::test]
async fn a_property_that_is_no_longer_filterable_keeps_its_values_and_ignores_the_address(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = authors().await?;
    let (books, properties) = books(&authors).await?;
    let (works, work_properties) = works(&authors).await?;
    let record = json!({ "title": "Dune", "year": 1965 });
    let book = item(&admin, &books, values(&properties, &record)).await?;
    let work =
        create!(Entity::factory() { entity_type_id: works.id, values: values(&work_properties, &record) }).await?;

    for (save, list, mut fields) in [
        (
            format!("/item-types/{}/properties", books.id),
            "/collection/books",
            json!(properties),
        ),
        (
            format!("/entity-types/{}/properties", works.id),
            "/entities/works",
            json!(work_properties),
        ),
    ] {
        let total = if list.starts_with("/entities") {
            "entities.total"
        } else {
            "items.total"
        };
        let filtered = format!("{list}?filters[title]=dune&filters[year]=1");
        app.get(&filtered)
            .acting_as(&admin)
            .await
            .assert_inertia()
            .equals(total, 0);

        fields[1]["filterable"] = json!(false);
        fields[2]["filterable"] = json!(false);
        fields[2]["default_filter"] = json!("between");
        app.put(&save)
            .acting_as(&admin)
            .json(json!({ "properties": fields }))
            .await
            .assert_redirect();

        // The other filter of the address still counts.
        app.get(&filtered)
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("filters", json!({ "title": "dune" }))
            .equals(total, 1);
        // How its filter starts is kept, for the day it has one again.
        assert_eq!(
            last_activity().await?.attribute_changes,
            json!({
                "old": { "filterable": true, "default_filter": "exactly" },
                "attributes": { "filterable": false, "default_filter": "between" },
            })
        );
    }

    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": [{ "label": "Pages", "slug": "pages", "kind": "number", "filterable": "maybe" }] }))
        .await
        .assert_invalid_messages(&[("properties.0.filterable", "errors.invalid")]);

    assert_eq!(Item::find_or_fail(book.id).await?.values, book.values);
    assert_eq!(Entity::find_or_fail(work.id).await?.values, work.values);

    Ok(())
}

#[laravel::test]
async fn the_types_of_a_shared_property_are_all_filterable_or_none(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let shared = create!(SharedProperty {
        label: "Year",
        slug: "year",
        kind: PropertyKind::Number
    })
    .await?;
    let types = [ItemType::factory().create().await?, ItemType::factory().create().await?];
    // The form of a type can't say otherwise, whatever it sends.
    let use_it = |item_type: &ItemType, id: Option<Ulid>, filterable: bool| {
        app.put(format!("/item-types/{}/properties", item_type.id))
            .acting_as(&admin)
            .json(json!({ "properties": [
                { "id": id, "shared_property_id": shared.id, "filterable": filterable },
            ] }))
    };
    for item_type in &types {
        use_it(item_type, None, false).await.assert_redirect();
        assert!(item_type.properties().first_or_fail().await?.filterable);
    }

    app.put(format!("/item-types/shared-properties/{}", shared.id))
        .acting_as(&admin)
        .json(json!({ "property": {
            "label": "Year", "slug": "year", "kind": "number", "filterable": false,
        } }))
        .await
        .assert_redirect();

    assert_eq!(
        last_activity().await?.attribute_changes,
        json!({ "old": { "filterable": true }, "attributes": { "filterable": false } })
    );
    for item_type in &types {
        let year = item_type.properties().first_or_fail().await?;
        assert!(!year.filterable);
        use_it(item_type, Some(year.id), true).await.assert_redirect();
        assert!(!item_type.properties().first_or_fail().await?.filterable);
    }

    Ok(())
}

#[laravel::test]
async fn the_properties_from_before_are_filterable_as_their_kind_says(app: Application) -> laravel::Result<()> {
    let authors = authors().await?;
    let (books, _) = books(&authors).await?;
    let (works, _) = works(&authors).await?;
    for (slug, kind) in PROPERTIES {
        create!(SharedProperty {
            label: slug,
            slug,
            kind
        })
        .await?;
    }
    db::transaction(async |tx| {
        for table in ["item_type_properties", "entity_type_properties", "shared_properties"] {
            tx.schema()
                .alter(table, |table| {
                    table.drop_column("filterable");
                })
                .await?;
        }

        Ok(())
    })
    .await?;
    db::table("migrations")
        .filter(col("migration").eq("2026_12_23_000002_add_filterable_to_properties"))
        .delete()
        .await?;

    app.command("migrate --force").await.assert_successful();

    let expected = [true, false, true, true, false, true, true, true];
    let of_items = books.properties().order_by(ItemTypeProperty::position);
    assert_eq!(of_items.pluck(ItemTypeProperty::filterable).await?, expected);
    let of_entities = works.properties().order_by(EntityTypeProperty::position);
    assert_eq!(of_entities.pluck(EntityTypeProperty::filterable).await?, expected);
    let shared = SharedProperty::query().order_by(SharedProperty::id);
    assert_eq!(shared.pluck(SharedProperty::filterable).await?, expected);

    Ok(())
}
