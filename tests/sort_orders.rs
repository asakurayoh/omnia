//! The order of the pages of items and entities: what they can be sorted by, the order of the address, and the one that
//! each user chose for each list. The titles that sort them are at the end; `concurrent_saves.rs` has those saved at
//! the same time.

use app::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, ListPreference, PropertyKind,
    PropertyValues, SharedProperty, Titles, TypeProperty, User,
};
use app::testing::activities;
use laravel::Application;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A property of each kind that can be sortable, by its slug.
const PROPERTIES: [(&str, PropertyKind); 5] = [
    ("name", PropertyKind::Text),
    ("year", PropertyKind::Number),
    ("read", PropertyKind::Boolean),
    ("bought", PropertyKind::Date),
    ("author", PropertyKind::Entity),
];

async fn books(authors: &EntityType, sortable: bool) -> laravel::Result<(ItemType, Vec<ItemTypeProperty>)> {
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
                sortable,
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
                sortable: true,
                position,
            })
            .await?,
        );
    }

    Ok((works, properties))
}

/// Stored values, from values by slug.
fn values(properties: &[impl TypeProperty], by_slug: &Value) -> PropertyValues {
    let by_slug = by_slug.as_object().expect("values by slug");

    properties
        .iter()
        .filter_map(|property| Some((property.id(), by_slug.get(property.slug())?.clone())))
        .collect()
}

async fn titled(user: &User, item_type: &ItemType, title: &str) -> laravel::Result<Item> {
    create!(Item::factory() {
        user_id: user.id,
        item_type_id: item_type.id,
        title: Some(title.to_owned()),
        sort_title: Some(title.to_owned()),
    })
    .await
}

/// A stored sort title: the title, then the subtitle.
fn sort_title(title: Option<&str>, subtitle: Option<&str>) -> Option<String> {
    let title = title?;

    Some(subtitle.map_or(title.to_owned(), |subtitle| format!("{title}\t{subtitle}")))
}

/// The ids that the page at `path` lists, in its order.
async fn listed(app: &Application, user: &User, path: &str) -> Vec<String> {
    let response = app.get(path).acting_as(user).await;
    let page = response.assert_ok().assert_inertia();
    let list = if path.starts_with("/entities") {
        "entities"
    } else {
        "items"
    };
    let records = page.prop(list).expect("a list")["data"].clone();

    records
        .as_array()
        .expect("a list")
        .iter()
        .map(|record| record["id"].as_str().expect("an id").to_owned())
        .collect()
}

/// The order that the page at `path` shows.
async fn order(app: &Application, user: &User, path: &str) -> (String, String) {
    let response = app.get(path).acting_as(user).await;
    let sort = response.assert_inertia().prop("sort").expect("an order").clone();
    let text = |key: &str| sort[key].as_str().expect("a text").to_owned();

    (text("by"), text("direction"))
}

fn is(by: &str, direction: &str) -> (String, String) {
    (by.to_owned(), direction.to_owned())
}

async fn choose(app: &Application, user: &User, order: Value) -> TestResponse {
    app.put("/sort-order").acting_as(user).json(order).await
}

#[laravel::test]
async fn items_and_entities_are_sorted_by_each_choice_in_both_directions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let mut author_ids = Vec::new();
    for (title, subtitle) in [("Zola", None), ("élisabeth", Some("B")), ("Elisabeth", Some("a"))] {
        let author = create!(Entity::factory() {
            entity_type_id: authors.id,
            title: Some(title.to_owned()),
            sort_title: sort_title(Some(title), subtitle),
        })
        .await?;
        author_ids.push(author.id);
    }
    let (books, book_properties) = books(&authors, true).await?;
    let (works, work_properties) = works(&authors).await?;

    // The one without any value was added between the others.
    let records = [
        (
            Some("Émile"),
            Some("b"),
            json!({ "name": "Tome 11", "year": 1965, "read": true, "bought": "2020-05", "author": [author_ids[0]] }),
        ),
        (
            Some("emile"),
            Some("Á"),
            json!({ "name": "Zoo", "year": -44, "read": false, "bought": "2020", "author": [author_ids[1]] }),
        ),
        (None, None, json!({})),
        (
            Some("Dune"),
            None,
            json!({
                "name": "Tome 100", "year": 1000, "read": true, "bought": "2020-05-02",
                "author": [{ "entity": author_ids[2] }],
            }),
        ),
        (
            Some("EMILE"),
            None,
            json!({ "name": "tome 9", "year": 200, "read": false, "bought": "1999-12-31", "author": [author_ids[2]] }),
        ),
    ];
    let (mut items, mut entities) = (Vec::new(), Vec::new());
    for (title, subtitle, by_slug) in &records {
        let sort_title = sort_title(*title, *subtitle);
        let item = create!(Item::factory() {
            user_id: user.id,
            item_type_id: books.id,
            values: values(&book_properties, by_slug),
            sort_title: sort_title.clone(),
        })
        .await?;
        items.push(item.id.to_string());
        let entity = create!(Entity::factory() {
            entity_type_id: works.id,
            values: values(&work_properties, by_slug),
            sort_title,
        })
        .await?;
        entities.push(entity.id.to_string());
        app.travel(1.minutes());
    }

    for (sort, expected, reversed) in [
        ("created", [0, 1, 2, 3, 4], [4, 3, 2, 1, 0]),
        // The same title: the subtitle decides, after none.
        ("title", [3, 4, 1, 0, 2], [0, 1, 4, 3, 2]),
        // Numbers in order, and no case.
        ("name", [4, 0, 3, 1, 2], [1, 3, 0, 4, 2]),
        ("year", [1, 4, 3, 0, 2], [0, 3, 4, 1, 2]),
        ("read", [1, 4, 0, 3, 2], [3, 0, 4, 1, 2]),
        ("bought", [4, 1, 0, 3, 2], [3, 0, 1, 4, 2]),
        // By the titles of the entities, then by their subtitles.
        ("author", [3, 4, 1, 0, 2], [0, 1, 4, 3, 2]),
    ] {
        for (direction, expected) in [("asc", expected), ("desc", reversed)] {
            let query = format!("sort={sort}&direction={direction}");
            let sorted = |ids: &[String]| expected.map(|index| ids[index].clone()).to_vec();

            let path = format!("/collection/books?{query}");
            assert_eq!(listed(&app, &user, &path).await, sorted(&items), "items: {query}");
            let path = format!("/entities/works?{query}");
            assert_eq!(listed(&app, &user, &path).await, sorted(&entities), "entities: {query}");
        }
    }
    // Every item has the two fixed choices too.
    let titles = [3, 4, 1, 0, 2].map(|index| items[index].clone());
    assert_eq!(listed(&app, &user, "/?sort=title").await, titles);

    Ok(())
}

#[laravel::test]
async fn a_list_offers_the_sortable_properties_after_its_fixed_choices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let (_, mut properties) = books(&authors, false).await?;
    let fixed = json!([
        { "by": "created", "label": null, "kind": "date", "direction": "desc" },
        { "by": "title", "label": null, "kind": "text", "direction": "asc" },
    ]);

    // None until an administrator says so.
    app.get("/collection/books")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("sort.choices", fixed.clone());

    // A property can have the name of a fixed choice.
    let [name, year, read, ..] = &mut properties[..] else {
        panic!("the properties of the books");
    };
    update!(name {
        sortable: true,
        slug: "title",
        label: "Name"
    })
    .await?;
    update!(year { sortable: true }).await?;
    update!(read { sortable: true }).await?;
    app.get("/collection/books?sort=property_title&direction=desc")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("sort.by", "property_title")
        .equals("sort.direction", "desc")
        .equals(
            "sort.choices",
            json!([
                fixed[0], fixed[1],
                { "by": "property_title", "label": "Name", "kind": "text", "direction": "asc" },
                { "by": "year", "label": "year", "kind": "number", "direction": "asc" },
                { "by": "read", "label": "read", "kind": "boolean", "direction": "desc" },
            ]),
        );

    // The types don't have the same properties.
    app.get("/?sort=year")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("sort.by", "created")
        .equals("sort.choices", fixed);

    Ok(())
}

#[laravel::test]
async fn a_property_is_sortable_only_when_its_values_have_one_order(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let books = create!(ItemType::factory() { slug: "books" }).await?;
    let works = create!(EntityType::factory() { slug: "works" }).await?;
    let property = |slug: &str, kind: &str, changes: Value| {
        let mut property = json!({ "label": slug, "slug": slug, "kind": kind, "required": false, "sortable": true });
        for (key, value) in changes.as_object().expect("the changes are an object") {
            property[key] = value.clone();
        }

        property
    };
    let linked = |multiple: bool| json!({ "entity_type_id": authors.id, "multiple": multiple });
    let form = json!({ "properties": [
        property("text", "text", json!({})),
        property("number", "number", json!({})),
        property("boolean", "boolean", json!({})),
        property("date", "date", json!({})),
        property("author", "entity", linked(false)),
        property("summary", "long_text", json!({})),
        property("site", "url", json!({})),
        property("authors", "entity", linked(true)),
        { "label": "unsaid", "slug": "unsaid", "kind": "text", "required": false },
    ] });

    let expected = [true, true, true, true, true, false, false, false, false];
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(form.clone())
        .await
        .assert_redirect();
    let saved = books.properties().order_by(ItemTypeProperty::position).get().await?;
    assert_eq!(
        saved.iter().map(|property| property.sortable).collect::<Vec<_>>(),
        expected
    );
    app.put(format!("/entity-types/{}/properties", works.id))
        .acting_as(&admin)
        .json(form)
        .await
        .assert_redirect();
    let of_works = works.properties().order_by(EntityTypeProperty::position).get().await?;
    assert_eq!(
        of_works.iter().map(|property| property.sortable).collect::<Vec<_>>(),
        expected
    );

    // Linking to several entities takes it away.
    let mut fields = serde_json::to_value(&saved)?;
    fields[4]["multiple"] = json!(true);
    app.put(format!("/item-types/{}/properties", books.id))
        .acting_as(&admin)
        .json(json!({ "properties": fields }))
        .await
        .assert_redirect();
    assert!(!ItemTypeProperty::find_or_fail(saved[4].id).await?.sortable);

    // The types that share a property have it the same.
    app.post("/item-types/shared-properties")
        .acting_as(&admin)
        .json(json!({ "property": property("year", "number", json!({})) }))
        .await
        .assert_redirect();
    let shared = SharedProperty::query().first_or_fail().await?;
    assert!(shared.sortable);
    let films = create!(ItemType::factory() { slug: "films" }).await?;
    app.put(format!("/item-types/{}/properties", films.id))
        .acting_as(&admin)
        .json(json!({ "properties": [{ "shared_property_id": shared.id, "required": false }] }))
        .await
        .assert_redirect();
    assert!(films.properties().first_or_fail().await?.sortable);

    Ok(())
}

#[laravel::test]
async fn items_start_with_the_newest_and_entities_with_the_first_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    books(&authors, true).await?;

    for (path, expected) in [
        ("/", is("created", "desc")),
        ("/collection/books", is("created", "desc")),
        ("/entities/authors", is("title", "asc")),
        // An order that the list doesn't have, or no longer has.
        ("/collection/books?sort=publisher&direction=asc", is("created", "desc")),
        ("/entities/authors?sort=year&direction=desc", is("title", "asc")),
        // A direction that makes no sense, or none, is the one that the choice starts with.
        ("/collection/books?sort=year&direction=up", is("year", "asc")),
        ("/collection/books?sort=bought", is("bought", "desc")),
        ("/collection/books?direction=asc", is("created", "desc")),
        ("/collection/books?sort[]=year", is("created", "desc")),
    ] {
        assert_eq!(order(&app, &user, path).await, expected, "{path}");
    }

    Ok(())
}

#[laravel::test]
async fn an_order_is_remembered_for_its_user_and_its_list_alone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let (books, properties) = books(&authors, true).await?;
    let logged = activities().await?.len();

    choose(&app, &user, json!({ "sort": "title", "direction": "desc" }))
        .await
        .assert_no_content();
    for direction in ["asc", "desc"] {
        choose(
            &app,
            &user,
            json!({ "item_type_id": books.id, "sort": "year", "direction": direction }),
        )
        .await
        .assert_no_content();
    }
    choose(
        &app,
        &user,
        json!({ "entity_type_id": authors.id, "sort": "created", "direction": "asc" }),
    )
    .await
    .assert_no_content();

    // One row for each list, even for the one of every item, and nothing in the activity log.
    choose(&app, &user, json!({ "sort": "title", "direction": "desc" }))
        .await
        .assert_no_content();
    assert_eq!(ListPreference::query().count().await?, 3);
    assert_eq!(activities().await?.len(), logged);

    for (path, expected) in [
        ("/", is("title", "desc")),
        ("/collection/books", is("year", "desc")),
        ("/entities/authors", is("created", "asc")),
    ] {
        assert_eq!(order(&app, &user, path).await, expected, "{path}");
    }
    assert_eq!(order(&app, &other, "/").await, is("created", "desc"));
    assert_eq!(order(&app, &other, "/collection/books").await, is("created", "desc"));

    // An address has its own order, and leaves the one remembered.
    let address = "/collection/books?sort=title&direction=asc";
    assert_eq!(order(&app, &user, address).await, is("title", "asc"));
    assert_eq!(order(&app, &user, "/collection/books").await, is("year", "desc"));

    // It follows the property when its slug changes, until the list is no longer sorted by it.
    let mut year = properties[1].clone();
    update!(year { slug: "published" }).await?;
    assert_eq!(order(&app, &user, "/collection/books").await, is("published", "desc"));
    update!(year { sortable: false }).await?;
    assert_eq!(order(&app, &user, "/collection/books").await, is("created", "desc"));

    Ok(())
}

#[laravel::test]
async fn only_an_order_that_the_list_has_is_saved(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let (books, _) = books(&authors, false).await?;
    let title = json!({ "sort": "title", "direction": "asc" });

    app.put("/sort-order").json(title.clone()).await.assert_unauthorized();
    for (order, field) in [
        (json!({ "sort": "year", "direction": "asc" }), "sort"),
        (
            json!({ "item_type_id": books.id, "sort": "year", "direction": "asc" }),
            "sort",
        ),
        (json!({ "sort": "title", "direction": "up" }), "direction"),
        (json!({ "direction": "asc" }), "sort"),
        (
            json!({ "item_type_id": books.id, "entity_type_id": authors.id, "sort": "title", "direction": "asc" }),
            "entity_type_id",
        ),
    ] {
        choose(&app, &user, order).await.assert_invalid(&[field]);
    }
    let gone = json!({ "item_type_id": authors.id, "sort": "title", "direction": "asc" });
    choose(&app, &user, gone).await.assert_not_found();
    assert_eq!(ListPreference::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_order_stays_from_page_to_page_with_the_filters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let (books, properties) = books(&authors, true).await?;
    let mut ids = Vec::new();
    for number in 0..31 {
        let by_slug = json!({ "name": format!("Book {number:02}"), "year": 1965 });
        let values = values(&properties, &by_slug);
        ids.push(
            create!(Item::factory() { user_id: user.id, item_type_id: books.id, values })
                .await?
                .id
                .to_string(),
        );
    }

    let query = "filters%5Byear%5D=1965&sort=name&direction=desc";
    let first = app
        .get(format!("/collection/books?{query}"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .prop("items")
        .expect("a list")
        .clone();
    assert_eq!(first["data"][0]["id"], ids[30].as_str());
    let next = first["next_page_url"].as_str().expect("a next page");
    assert!(next.ends_with(&format!("?{query}&page=2")), "{next}");
    assert_eq!(
        listed(&app, &user, app::testing::path_of(next).as_str()).await,
        [ids[0].clone()]
    );

    Ok(())
}

#[laravel::test]
async fn adding_opens_the_page_that_holds_the_new_one_in_the_order_chosen(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    let (books, _) = books(&authors, false).await?;
    for number in 0..35 {
        titled(&user, &books, &format!("Book {number:02}")).await?;
        create!(Entity::factory() { entity_type_id: authors.id, sort_title: Some(format!("Author {number:02}")) })
            .await?;
    }
    choose(&app, &user, json!({ "sort": "title", "direction": "asc" }))
        .await
        .assert_no_content();
    choose(
        &app,
        &user,
        json!({ "entity_type_id": authors.id, "sort": "title", "direction": "desc" }),
    )
    .await
    .assert_no_content();

    // Untitled, so the last ones. The page of the books still starts with the newest.
    let item = json!({ "item_type_id": books.id, "values": {} });
    let add = |from: &str| app.post("/items").from(from).acting_as(&user).json(item.clone());
    add("/").await.assert_redirect_to("/?page=2");
    add("/collection/books").await.assert_redirect_to("/collection/books");
    app.post("/entities")
        .acting_as(&user)
        .json(json!({ "entity_type_id": authors.id, "values": {} }))
        .header("Accept", "text/html")
        .await
        .assert_redirect_to("/entities/authors?page=2");

    Ok(())
}

/// Books titled by their name, with their author as a subtitle, and authors titled by theirs, with their own author as
/// a subtitle: an entity type can be in the header of another that is in its own.
async fn headed(app: &Application, admin: &User) -> laravel::Result<(ItemType, EntityType, EntityType)> {
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    create!(authors.properties() {
        label: "Name", slug: "name", kind: PropertyKind::Text, required: false, position: 0,
    })
    .await?;
    let (works, _) = works(&authors).await?;
    for entity_type in [&authors, &works] {
        create!(entity_type.properties() {
            label: "Summary", slug: "summary", kind: PropertyKind::Text, required: false, position: 9,
        })
        .await?;
    }
    create!(authors.properties() {
        label: "Work", slug: "author", kind: PropertyKind::Entity, required: false,
        linked_entity_type_id: Some(works.id), position: 1,
    })
    .await?;
    let (books, _) = books(&authors, false).await?;
    for path in [
        format!("/item-types/{}/header", books.id),
        format!("/entity-types/{}/header", works.id),
        format!("/entity-types/{}/header", authors.id),
    ] {
        save_header(app, admin, &path, "name").await;
    }

    Ok((books, authors, works))
}

/// A header with the property `title`, and the author as a subtitle when there is one.
async fn save_header(app: &Application, admin: &User, path: &str, title: &str) {
    let title = json!([{ "property": title }]);
    let templates = json!([{ "title": title, "subtitle": [{ "property": "author" }] }, { "title": title }]);
    app.put(path)
        .acting_as(admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": templates } }))
        .await
        .assert_redirect();
}

/// The values of a form, by property.
fn form(properties: &[impl TypeProperty], by_slug: &Value) -> Value {
    json!({ "values": values(properties, by_slug) })
}

async fn item_heading(item: &Item) -> laravel::Result<(Option<String>, Option<String>)> {
    let item = Item::find_or_fail(item.id).await?;

    Ok(heading_of(item.title, item.sort_title))
}

async fn entity_heading(entity: &Entity) -> laravel::Result<(Option<String>, Option<String>)> {
    let entity = Entity::find_or_fail(entity.id).await?;

    Ok(heading_of(entity.title, entity.sort_title))
}

/// The title, and the subtitle that follows it in the sort title of a type without a custom one.
fn heading_of(title: Option<String>, sort_title: Option<String>) -> (Option<String>, Option<String>) {
    let mut parts = sort_title.iter().flat_map(|sort_title| sort_title.split('\t'));
    assert_eq!(parts.next(), title.as_deref());
    let subtitle = parts.next().map(str::to_owned);

    (title, subtitle)
}

fn heading(title: &str, subtitle: &str) -> (Option<String>, Option<String>) {
    let text = |text: &str| (!text.is_empty()).then(|| text.to_owned());

    (text(title), text(subtitle))
}

#[laravel::test]
async fn the_titles_that_sort_items_follow_their_values_their_entities_and_their_header(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (books, authors, _) = headed(&app, &admin).await?;
    let properties = books.properties().get().await?;
    let of_authors = authors.properties().get().await?;
    let save_author = |name: &str| form(&of_authors, &json!({ "name": name }));

    let mut added = save_author("Herbert");
    added["entity_type_id"] = json!(authors.id);
    app.post("/entities").acting_as(&admin).json(added).await.assert_ok();
    let herbert = Entity::query().first_or_fail().await?;
    let mut added = form(
        &properties,
        &json!({ "name": "Dune", "year": 1965, "author": [herbert.id] }),
    );
    added["item_type_id"] = json!(books.id);
    app.post("/items").acting_as(&admin).json(added).await.assert_redirect();
    let dune = Item::query().first_or_fail().await?;
    assert_eq!(item_heading(&dune).await?, heading("Dune", "Herbert"));

    let by_slug = json!({ "name": "Dune Messiah", "year": 1969, "author": [herbert.id] });
    app.put(format!("/items/{}", dune.id))
        .acting_as(&admin)
        .json(form(&properties, &by_slug))
        .await
        .assert_redirect();
    assert_eq!(item_heading(&dune).await?, heading("Dune Messiah", "Herbert"));

    // Not an edit of the item: neither its date nor the activity log has it.
    app.travel(1.days());
    let (updated_at, logged) = (Item::find_or_fail(dune.id).await?.updated_at, activities().await?.len());
    app.put(format!("/entities/{}", herbert.id))
        .acting_as(&admin)
        .json(save_author("Frank Herbert"))
        .await
        .assert_redirect();
    assert_eq!(item_heading(&dune).await?, heading("Dune Messiah", "Frank Herbert"));
    assert_eq!(Item::find_or_fail(dune.id).await?.updated_at, updated_at);
    assert_eq!(activities().await?.len(), logged + 1);

    save_header(&app, &admin, &format!("/item-types/{}/header", books.id), "year").await;
    assert_eq!(item_heading(&dune).await?, heading("1969", "Frank Herbert"));

    Ok(())
}

#[laravel::test]
async fn the_titles_that_sort_items_follow_the_formats_and_the_language(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (books, _, _) = headed(&app, &admin).await?;
    let properties = books.properties().order_by(ItemTypeProperty::position).get().await?;
    let written = values(&properties, &json!({ "name": "9782070368228", "bought": "1965-08" }));
    let item = create!(Item::factory() { user_id: admin.id, item_type_id: books.id, values: written }).await?;
    let path = format!("/item-types/{}", books.id);

    let mut fields = serde_json::to_value(&properties)?;
    fields[0]["rules"] = json!({ "format": "isbn" });
    app.put(format!("{path}/properties"))
        .acting_as(&admin)
        .json(json!({ "properties": fields }))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(item_heading(&item).await?, heading("978-2-07-036822-8", ""));

    // The same through a property that the type shares.
    app.post("/item-types/shared-properties")
        .acting_as(&admin)
        .json(json!({ "property": { "label": "Code", "slug": "code", "kind": "text" } }))
        .await
        .assert_redirect();
    let shared = SharedProperty::query().first_or_fail().await?;
    let mut name = ItemTypeProperty::find_or_fail(properties[0].id).await?;
    update!(name {
        shared_property_id: Some(shared.id),
        rules: None
    })
    .await?;
    app.put(format!("/item-types/shared-properties/{}", shared.id))
        .acting_as(&admin)
        .json(json!({
            "property": { "label": "Code", "slug": "code", "kind": "text", "rules": { "format": "barcode" } },
        }))
        .await
        .assert_redirect();
    assert_eq!(item_heading(&item).await?, heading("9782070368228", ""));

    save_header(&app, &admin, &format!("{path}/header"), "bought").await;
    assert_eq!(item_heading(&item).await?, heading("August 1965", ""));
    app.put("/settings/general")
        .acting_as(&admin)
        .form([("locale", "fr")])
        .await
        .assert_redirect();
    assert_eq!(item_heading(&item).await?, heading("août 1965", ""));

    Ok(())
}

#[laravel::test]
async fn two_entities_can_show_each_other_in_their_subtitles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (_, authors, works) = headed(&app, &admin).await?;
    let (of_authors, of_works) = (authors.properties().get().await?, works.properties().get().await?);
    let author = create!(Entity::factory() { entity_type_id: authors.id }).await?;
    let work = create!(Entity::factory() { entity_type_id: works.id }).await?;
    let edit = async |entity: &Entity, form: Value| {
        app.put(format!("/entities/{}", entity.id))
            .acting_as(&admin)
            .json(form)
            .await
            .assert_redirect();
    };

    edit(
        &author,
        form(&of_authors, &json!({ "name": "Herbert", "author": [work.id] })),
    )
    .await;
    edit(
        &work,
        form(&of_works, &json!({ "name": "Dune", "author": [author.id] })),
    )
    .await;
    assert_eq!(entity_heading(&author).await?, heading("Herbert", "Dune"));
    assert_eq!(entity_heading(&work).await?, heading("Dune", "Herbert"));

    edit(
        &author,
        form(&of_authors, &json!({ "name": "Frank", "author": [work.id] })),
    )
    .await;
    assert_eq!(entity_heading(&author).await?, heading("Frank", "Dune"));
    assert_eq!(entity_heading(&work).await?, heading("Dune", "Frank"));

    // Without a title, one has nothing to show in the other, whichever type comes first.
    for (entity_type, untitled) in [(&authors, 0), (&works, 1)] {
        let path = format!("/entity-types/{}/header", entity_type.id);

        save_header(&app, &admin, &path, "summary").await;
        let mut expected = [heading("Frank", ""), heading("Dune", "")];
        expected[untitled] = heading("", "");
        assert_eq!([entity_heading(&author).await?, entity_heading(&work).await?], expected);

        save_header(&app, &admin, &path, "name").await;
        assert_eq!(
            [entity_heading(&author).await?, entity_heading(&work).await?],
            [heading("Frank", "Dune"), heading("Dune", "Frank")]
        );
    }

    Ok(())
}

#[laravel::test]
async fn the_titles_of_what_exists_already_are_filled_at_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (books, authors, _) = headed(&app, &admin).await?;
    let named = values(&authors.properties().get().await?, &json!({ "name": "Herbert" }));
    let author = create!(Entity::factory() { entity_type_id: authors.id, values: named }).await?;
    let written = values(
        &books.properties().get().await?,
        &json!({ "name": "Dune", "author": [author.id] }),
    );
    let item = create!(Item::factory() { user_id: admin.id, item_type_id: books.id, values: written }).await?;

    Titles::lock().await?.refresh_all().await?;

    assert_eq!(entity_heading(&author).await?, heading("Herbert", ""));
    assert_eq!(item_heading(&item).await?, heading("Dune", "Herbert"));

    Ok(())
}
