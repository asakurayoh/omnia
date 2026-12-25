//! The page of an entity, whose type gives it one, with what uses it.

use std::collections::HashMap;

use app::actions::entities;
use app::actions::images::ImageChange;
use app::models::{
    Entity, EntityType, EntityTypeProperty, Gender, Header, Item, ItemType, PropertyKind, PropertyValues, User,
};
use app::testing::last_activity;
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Countries, whose entities have a page, and publishers, which link to one and have none, with books that link to one
/// too.
struct World {
    app: Application,
    user: User,
    countries: EntityType,
    country_name: Ulid,
    publishers: EntityType,
    publisher_name: Ulid,
    publisher_country: Ulid,
    books: ItemType,
    book_country: Ulid,
}

impl World {
    async fn new(app: Application) -> laravel::Result<Self> {
        let (countries, country_name) = entity_type("Countries", 0, true).await?;
        let (publishers, publisher_name) = entity_type("Publishers", 1, false).await?;
        let publisher_country = linking(&publishers, &countries).await?.id;
        let books = create!(ItemType::factory() { singular: "Book", plural: "Books", slug: "books" }).await?;
        let book_country = create!(books.properties() {
            label: "Country",
            slug: "country",
            kind: PropertyKind::Entity,
            required: false,
            entity_type_id: Some(countries.id),
            position: 0,
        })
        .await?;

        Ok(Self {
            app,
            user: User::factory().create().await?,
            countries,
            country_name,
            publishers,
            publisher_name,
            publisher_country,
            books,
            book_country: book_country.id,
        })
    }

    async fn country(&self, name: &str) -> laravel::Result<Entity> {
        entity(&self.countries, json!({ self.country_name.to_string(): name })).await
    }

    async fn publisher(&self, name: &str, country: &Entity) -> laravel::Result<Entity> {
        let values = json!({
            self.publisher_name.to_string(): name,
            self.publisher_country.to_string(): [country.id],
        });

        entity(&self.publishers, values).await
    }

    async fn book(&self, owner: &User, title: &str, country: &Entity) -> laravel::Result<Item> {
        create!(Item {
            user_id: owner.id,
            item_type_id: self.books.id,
            values: PropertyValues::from([(self.book_country, json!([country.id]))]),
            title: Some(title),
            sort_title: Some(title),
        })
        .await
    }

    fn page(&self, entity: &Entity) -> String {
        format!("/entities/countries/{}", entity.id)
    }

    async fn open(&self, user: &User, address: &str) -> TestResponse {
        self.app.get(address).acting_as(user).await
    }
}

/// A type titled by its first property, Name, whose entities have a page or not.
async fn entity_type(plural: &str, position: i32, has_page: bool) -> laravel::Result<(EntityType, Ulid)> {
    let id = laravel::str::ulid();
    let header: Header = serde_json::from_value(json!({
        "subtitle_position": "below",
        "templates": [{ "title": [{ "property": id, "prefix": "", "suffix": "" }], "subtitle": [] }],
    }))?;
    let entity_type = create!(EntityType::factory() {
        plural,
        slug: plural.to_lowercase(),
        position,
        header,
        has_page,
    })
    .await?;
    create!(entity_type.properties() {
        id,
        label: "Name",
        slug: "name",
        kind: PropertyKind::Text,
        required: true,
        position: 0,
    })
    .await?;

    Ok((entity_type, id))
}

/// A property of `from` that links to the entities of `to`.
async fn linking(from: &EntityType, to: &EntityType) -> laravel::Result<EntityTypeProperty> {
    create!(from.properties() {
        label: "Link",
        slug: "link",
        kind: PropertyKind::Entity,
        required: false,
        linked_entity_type_id: Some(to.id),
        position: 1,
    })
    .await
}

async fn entity(entity_type: &EntityType, values: Value) -> laravel::Result<Entity> {
    let values: HashMap<String, Value> = serde_json::from_value(values)?;

    entities::create(entity_type.id, values.into(), ImageChange::Keep, None, true).await
}

/// The ids of a list of the page, in its order.
fn has_ids(expected: Vec<Ulid>) -> impl Fn(Vec<Value>) -> bool {
    move |shown| {
        let ids: Vec<_> = shown
            .iter()
            .filter_map(|one| one["id"].as_str().map(str::to_owned))
            .collect();
        ids == expected.iter().map(Ulid::to_string).collect::<Vec<_>>()
    }
}

#[laravel::test]
async fn a_type_gives_its_entities_a_page_only_once_it_is_asked_to(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let definition = |slug: &str, more: Value| {
        let mut form = json!({
            "singular": "Author", "plural": "Authors", "gender": Gender::Masculine, "slug": slug,
            "properties": [{ "label": "Name", "slug": "name", "kind": "text" }],
            "header": { "subtitle_position": "below", "templates": [{ "title": [{ "property": "name" }] }] },
        });
        let more = more.as_object().expect("an object").clone();
        form.as_object_mut().expect("an object").extend(more);
        form
    };
    for (slug, more, expected) in [
        ("authors", json!({}), false),
        ("writers", json!({ "has_page": true }), true),
    ] {
        app.post("/entity-types")
            .acting_as(&admin)
            .json(definition(slug, more))
            .await
            .assert_redirect_to("/entity-types");
        let added = EntityType::query()
            .filter(EntityType::slug.eq(slug))
            .first_or_fail()
            .await?;
        assert_eq!(added.has_page, expected);
    }

    let authors = EntityType::query()
        .filter(EntityType::slug.eq("authors"))
        .first_or_fail()
        .await?;
    // Left out, it stays as it is.
    for more in [json!({ "has_page": true }), json!({})] {
        app.put(format!("/entity-types/{}", authors.id))
            .acting_as(&admin)
            .json(definition("authors", more))
            .await
            .assert_redirect_to("/entity-types");
        assert!(EntityType::find_or_fail(authors.id).await?.has_page);
    }
    assert_eq!(
        last_activity().await?.attribute_changes,
        json!({ "old": { "has_page": false }, "attributes": { "has_page": true } })
    );

    Ok(())
}

#[laravel::test]
async fn an_entity_has_a_page_only_when_its_type_gives_it_one(app: Application) -> laravel::Result<()> {
    let mut world = World::new(app).await?;
    let france = world.country("France").await?;
    let gallimard = world.publisher("Gallimard", &france).await?;
    let user = &world.user;

    world.app.get(world.page(&france)).await.assert_redirect_to("/login");
    world
        .open(user, &world.page(&france))
        .await
        .assert_inertia()
        .component("Entities/Show")
        .equals("entity.id", france.id.to_string())
        .equals("entityType.slug", "countries")
        .has_count("entityType.properties", 1)
        .has_count("entityTypes", 2)
        .has_count("itemTypes", 1);
    // The addresses that end like that of an entity still lead where they did.
    world
        .open(user, "/entities/countries/options")
        .await
        .assert_json_path("entities.0.id", france.id.to_string());
    world
        .open(user, &format!("/entities/{}/history", france.id))
        .await
        .assert_ok();

    for missing in [
        format!("/entities/publishers/{}", gallimard.id),
        format!("/entities/countries/{}", gallimard.id),
        format!("/entities/unknown/{}", france.id),
        format!("/entities/countries/{}", laravel::str::ulid()),
        "/entities/countries/france".to_owned(),
    ] {
        world.open(user, &missing).await.assert_not_found();
    }

    update!(world.countries { has_page: false }).await?;
    world.open(&world.user, &world.page(&france)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_page_lists_the_items_by_title_or_the_entities_that_use_it(app: Application) -> laravel::Result<()> {
    let world = World::new(app).await?;
    let user = &world.user;
    let france = world.country("France").await?;
    let japan = world.country("Japan").await?;
    let path = world.page(&france);
    let id = france.id.to_string();

    world
        .open(user, &path)
        .await
        .assert_inertia()
        .equals("items", Value::Null)
        .equals("entities", Value::Null)
        .equals("ownItemCounts", json!({}))
        .equals("entityCounts", json!({}));

    let gallimard = world.publisher("Gallimard", &france).await?;
    let editions = world.publisher("C&F éditions", &france).await?;
    world.publisher("Kodansha", &japan).await?;
    let publishers = json!({ &id: { world.publishers.id.to_string(): 2 } });
    world
        .open(user, &path)
        .await
        .assert_inertia()
        .equals("items", Value::Null)
        .satisfies("entities.data", has_ids(vec![editions.id, gallimard.id]))
        .equals("entityCounts", publishers.clone());

    let tome_10 = world.book(user, "Tome 10", &france).await?;
    let tome_9 = world.book(user, "tome 9", &france).await?;
    world.book(user, "Tome 1", &japan).await?;
    for address in [path.clone(), format!("{path}?tab=unknown")] {
        world
            .open(user, &address)
            .await
            .assert_inertia()
            .satisfies("items.data", has_ids(vec![tome_9.id, tome_10.id]))
            .equals("entities", Value::Null)
            .equals("ownItemCounts", json!({ &id: 2 }))
            .equals("entityCounts", publishers.clone());
    }
    world
        .open(user, &format!("{path}?tab=entities"))
        .await
        .assert_inertia()
        .equals("items", Value::Null)
        .satisfies("entities.data", has_ids(vec![editions.id, gallimard.id]));

    Ok(())
}

#[laravel::test]
async fn the_entities_that_link_to_it_are_by_type_then_title_in_pages(app: Application) -> laravel::Result<()> {
    let world = World::new(app).await?;
    let user = &world.user;
    // Before the publishers, in the order of the types, and linking to their own type.
    let borders = linking(&world.countries, &world.countries).await?;
    let france = world.country("France").await?;
    let mut expected = Vec::new();
    for number in (0..30).rev() {
        expected.insert(0, world.publisher(&format!("Publisher {number:02}"), &france).await?.id);
    }
    let values = |name: &str| json!({ world.country_name.to_string(): name, borders.id.to_string(): [france.id] });
    expected.insert(0, entity(&world.countries, values("Spain")).await?.id);
    // It links to itself, which doesn't count.
    world
        .app
        .put(format!("/entities/{}", france.id))
        .acting_as(user)
        .json(json!({ "values": values("France") }))
        .await
        .assert_redirect();
    world.book(user, "Dune", &france).await?;
    let path = world.page(&france);

    let last = expected.split_off(30);
    world
        .open(user, &format!("{path}?tab=entities"))
        .await
        .assert_inertia()
        .satisfies("entities.data", has_ids(expected))
        .equals("entities.total", 31)
        .satisfies("entities.next_page_url", move |url: String| {
            url.contains("tab=entities") && url.contains("page=2")
        });
    world
        .open(user, &format!("{path}?tab=entities&page=2"))
        .await
        .assert_inertia()
        .satisfies("entities.data", has_ids(last));
    world
        .app
        .get(format!("{path}?tab=entities&page=9"))
        .acting_as(user)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("entities.current_page", 2);

    Ok(())
}

#[laravel::test]
async fn nobody_sees_nor_counts_the_items_of_others_in_the_lists(app: Application) -> laravel::Result<()> {
    let world = World::new(app).await?;
    let admin = User::factory().admin().create().await?;
    let owner = User::factory().create().await?;
    let france = world.country("France").await?;
    let theirs = world.book(&owner, "Theirs", &france).await?;
    let path = world.page(&france);
    let id = france.id.to_string();

    for address in [path.clone(), format!("{path}?tab=items"), format!("{path}?page=1")] {
        for (user, everyones) in [(&world.user, json!({})), (&admin, json!({ &id: 1 }))] {
            let response = world.open(user, &address).await;
            response
                .assert_inertia()
                .equals("items", Value::Null)
                .equals("ownItemCounts", json!({}))
                // Only what keeps those who could delete it from doing so, as in the list.
                .equals("itemCounts", everyones);
            assert!(!response.text().contains(&theirs.id.to_string()));
        }
    }

    let own = world.book(&admin, "Own", &france).await?;
    world
        .open(&admin, &path)
        .await
        .assert_inertia()
        .satisfies("items.data", has_ids(vec![own.id]))
        .equals("items.total", 1)
        .equals("ownItemCounts", json!({ &id: 1 }));

    Ok(())
}

#[laravel::test]
async fn the_page_names_what_everything_on_it_links_to(app: Application) -> laravel::Result<()> {
    let world = World::new(app).await?;
    let borders = linking(&world.countries, &world.countries).await?;
    let spain = world.country("Spain").await?;
    let france = entity(
        &world.countries,
        json!({ world.country_name.to_string(): "France", borders.id.to_string(): [spain.id] }),
    )
    .await?;
    world.publisher("Gallimard", &france).await?;
    let title = |of: &Entity| format!("linkedEntities.{}.title", of.id);
    let path = world.page(&france);

    world
        .open(&world.user, &path)
        .await
        .assert_inertia()
        .has_count("linkedEntities", 2)
        .equals(&title(&spain), "Spain")
        .equals(&title(&france), "France");
    world.book(&world.user, "Dune", &france).await?;
    world
        .open(&world.user, &path)
        .await
        .assert_inertia()
        .has_count("linkedEntities", 2)
        .equals(&title(&spain), "Spain")
        .equals(&title(&france), "France");

    Ok(())
}

#[laravel::test]
async fn editing_an_entity_from_its_page_stays_there(app: Application) -> laravel::Result<()> {
    let world = World::new(app).await?;
    let france = world.country("Frnace").await?;
    let address = format!("{}?tab=entities&page=2", world.page(&france));

    world
        .app
        .put(format!("/entities/{}", france.id))
        .from(&address)
        .acting_as(&world.user)
        .json(json!({ "values": { world.country_name.to_string(): "France" } }))
        .await
        .assert_redirect_to(&address);

    Ok(())
}

#[laravel::test]
async fn deleting_an_entity_from_its_page_leads_to_the_list_of_its_type(app: Application) -> laravel::Result<()> {
    let world = World::new(app).await?;
    let admin = User::factory().admin().create().await?;
    let list = "/entities/countries";
    let filtered = "/entities/countries?filters%5Bname%5D=fr&sort=title&direction=desc&page=2";

    for (back, expected) in [
        (list, list),
        (filtered, filtered),
        ("", list),
        ("https://evil.example/", list),
        ("https://evil.example/entities/countries", list),
        ("//evil.example/entities/countries", list),
        ("///evil.example/", list),
        ("/\\evil.example/", list),
        ("/\t/evil.example/", list),
        ("javascript:alert(1)", list),
        ("/", list),
        ("/entities/countries/../../settings", list),
        ("/entities/publishers", list),
        ("/entities/countries/01ARZ3NDEKTSV4RRFFQ69G5FAV", list),
        ("/items/01ARZ3NDEKTSV4RRFFQ69G5FAV", list),
    ] {
        let france = world.country("France").await?;
        world
            .app
            .delete(format!("/entities/{}", france.id))
            .from(&world.page(&france))
            .acting_as(&admin)
            .json(json!({ "back": back }))
            .await
            .assert_redirect_to(expected);
        assert!(Entity::query().find(france.id).await?.is_none());
    }

    Ok(())
}

#[laravel::test]
async fn an_entity_in_use_is_refused_from_its_page_too(app: Application) -> laravel::Result<()> {
    let world = World::new(app).await?;
    let admin = User::factory().admin().create().await?;
    let france = world.country("France").await?;
    world.book(&world.user, "Dune", &france).await?;
    let delete = async |user: &User| {
        world
            .app
            .delete(format!("/entities/{}", france.id))
            .from(&world.page(&france))
            .acting_as(user)
            .json(json!({ "back": "/entities/countries" }))
            .await
    };

    delete(&world.user).await.assert_forbidden();
    delete(&admin).await.assert_invalid(&["entity"]);
    assert!(Entity::query().find(france.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn deleting_an_item_from_the_page_of_its_entity_stays_there(app: Application) -> laravel::Result<()> {
    let mut world = World::new(app).await?;
    let france = world.country("France").await?;
    let japan = world.country("Japan").await?;
    let delete = async |world: &World, from: String, form: Value| -> laravel::Result<TestResponse> {
        let book = world.book(&world.user, "Dune", &france).await?;

        Ok(world
            .app
            .delete(format!("/items/{}", book.id))
            .from(&from)
            .acting_as(&world.user)
            .json(form)
            .await)
    };
    let address = format!("{}?page=2", world.page(&france));

    delete(&world, address.clone(), json!({}))
        .await?
        .assert_redirect_to(&address);
    // Neither the page of an entity that the item doesn't use, nor one that a page sends, is a list it was in.
    delete(&world, world.page(&japan), json!({}))
        .await?
        .assert_redirect_to("/collection/books");
    delete(&world, address.clone(), json!({ "back": address.clone() }))
        .await?
        .assert_redirect_to("/collection/books");

    update!(world.countries { has_page: false }).await?;
    delete(&world, address, json!({}))
        .await?
        .assert_redirect_to("/collection/books");

    Ok(())
}
