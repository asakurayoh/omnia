//! The sort title of a type: what its items or its entities store for it, the lists that follow it, and the changes
//! that it follows or refuses. `concurrent_saves.rs` has those saved at the same time, and `sort_orders.rs` the other
//! orders of a list.

use app::models::{
    Entity, EntityType, EntityTypeProperty, Item, ItemType, ItemTypeProperty, PropertyKind, SharedProperty,
    TypeProperty, User,
};
use app::testing::{activities, last_activity};
use laravel::Application;
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The path of the requests of a type.
fn path_of(owner: &str, id: Ulid) -> String {
    format!("/{owner}-types/{id}")
}

fn id_of(properties: &[impl TypeProperty], slug: &str) -> Ulid {
    properties
        .iter()
        .find(|property| property.slug() == slug)
        .expect("a property")
        .id()
}

fn form(properties: &[impl TypeProperty], by_slug: &Value) -> Value {
    let values: serde_json::Map<String, Value> = by_slug
        .as_object()
        .expect("values by slug")
        .iter()
        .map(|(slug, value)| (id_of(properties, slug).to_string(), value.clone()))
        .collect();

    json!({ "values": values })
}

/// An application, its administrator, and types that sort each other: series, of one universe each, and books.
struct Library {
    app: Application,
    admin: User,
    universes: EntityType,
    series: EntityType,
    books: ItemType,
}

async fn entity_type(slug: &str, linked: Option<&EntityType>) -> laravel::Result<EntityType> {
    let entity_type = create!(EntityType::factory() { slug, plural: slug }).await?;
    for (position, (slug, kind)) in (0..).zip([
        ("name", PropertyKind::Text),
        ("rank", PropertyKind::Number),
        ("linked", PropertyKind::Entity),
    ]) {
        if kind != PropertyKind::Entity || linked.is_some() {
            create!(entity_type.properties() {
                label: slug,
                slug,
                kind,
                required: false,
                linked_entity_type_id: linked.filter(|_| kind == PropertyKind::Entity).map(|linked| linked.id),
                position,
            })
            .await?;
        }
    }

    Ok(entity_type)
}

impl Library {
    async fn new(app: Application) -> laravel::Result<Self> {
        let admin = User::factory().admin().create().await?;
        let universes = entity_type("universes", None).await?;
        let series = entity_type("series", Some(&universes)).await?;
        let books = create!(ItemType::factory() { slug: "books", plural: "Books" }).await?;
        for (position, (slug, kind)) in (0..).zip([
            ("title", PropertyKind::Text),
            ("series", PropertyKind::Entity),
            ("volume", PropertyKind::Number),
            ("year", PropertyKind::Number),
            ("read", PropertyKind::Boolean),
            ("bought", PropertyKind::Date),
            ("summary", PropertyKind::LongText),
            ("site", PropertyKind::Url),
            ("also-in", PropertyKind::Entity),
        ]) {
            create!(books.properties() {
                label: slug,
                slug,
                kind,
                required: false,
                entity_type_id: (kind == PropertyKind::Entity).then_some(series.id),
                multiple: slug == "also-in",
                position,
            })
            .await?;
        }

        let library = Self {
            app,
            admin,
            universes,
            series,
            books,
        };
        for (path, title) in [
            (path_of("entity", library.universes.id), "name"),
            (path_of("entity", library.series.id), "name"),
            (path_of("item", library.books.id), "title"),
        ] {
            let title = json!([{ "title": [{ "property": title }] }]);
            library.save_header(&path, title).await.assert_redirect();
        }

        Ok(library)
    }

    async fn save_header(&self, path: &str, templates: Value) -> TestResponse {
        self.put(
            &format!("{path}/header"),
            json!({ "header": { "subtitle_position": "below", "templates": templates } }),
        )
        .await
    }

    async fn put(&self, path: &str, body: Value) -> TestResponse {
        self.app.put(path).acting_as(&self.admin).json(body).await
    }

    async fn sort_books(&self, lines: Value) -> TestResponse {
        let path = format!("{}/sort-title", path_of("item", self.books.id));

        self.put(&path, json!({ "sort_title": lines })).await
    }

    async fn sort_entities(&self, entity_type: &EntityType, lines: Value) -> TestResponse {
        let path = format!("{}/sort-title", path_of("entity", entity_type.id));

        self.put(&path, json!({ "sort_title": lines })).await
    }

    async fn book(&self, values: Value) -> laravel::Result<Item> {
        let mut form = form(&self.books.properties().get().await?, &values);
        form["item_type_id"] = json!(self.books.id);
        self.app
            .post("/items")
            .acting_as(&self.admin)
            .json(form)
            .await
            .assert_redirect();

        Item::query().order_by(Item::id.desc()).first_or_fail().await
    }

    async fn entity(&self, entity_type: &EntityType, values: Value) -> laravel::Result<Entity> {
        let mut form = form(&entity_type.properties().get().await?, &values);
        form["entity_type_id"] = json!(entity_type.id);
        self.app
            .post("/entities")
            .acting_as(&self.admin)
            .json(form)
            .await
            .assert_ok();

        Entity::query().order_by(Entity::id.desc()).first_or_fail().await
    }

    async fn edit(&self, entity: &Entity, values: Value) -> laravel::Result<()> {
        let properties = EntityTypeProperty::query()
            .filter(EntityTypeProperty::entity_type_id.eq(entity.entity_type_id))
            .get()
            .await?;
        self.put(&format!("/entities/{}", entity.id), form(&properties, &values))
            .await
            .assert_redirect();

        Ok(())
    }

    /// The titles of the books of the page at `path`, in its order; empty for an untitled one.
    async fn titles(&self, path: &str) -> laravel::Result<Vec<String>> {
        let title = id_of(&self.books.properties().get().await?, "title").to_string();
        let response = self.app.get(path).acting_as(&self.admin).await;
        let items = response.assert_ok().assert_inertia().prop("items").expect("a list")["data"].clone();

        Ok(items
            .as_array()
            .expect("a list")
            .iter()
            .map(|item| item["values"][&title].as_str().unwrap_or_default().to_owned())
            .collect())
    }

    async fn sorted(&self) -> laravel::Result<Vec<String>> {
        self.titles("/collection/books?sort=title&direction=asc").await
    }

    /// The properties of the books as the Properties dialog sends them.
    async fn fields(&self) -> laravel::Result<Vec<Value>> {
        let properties = self
            .books
            .properties()
            .order_by(ItemTypeProperty::position)
            .get()
            .await?;

        Ok(serde_json::from_value(serde_json::to_value(properties)?)?)
    }

    /// The slugs of the sort title of the books.
    async fn lines(&self) -> laravel::Result<Value> {
        let sort_title = serde_json::to_value(ItemType::find_or_fail(self.books.id).await?.sort_title)?;
        let properties = self.books.properties().get().await?;
        let slug = |id: &Value| -> Value {
            properties
                .iter()
                .find(|property| json!(property.id) == *id)
                .map_or(Value::Null, |property| json!(property.slug))
        };

        Ok(sort_title.as_array().map_or(Value::Null, |lines| {
            lines
                .iter()
                .map(|line| line.as_array().expect("a line").iter().map(slug).collect::<Value>())
                .collect()
        }))
    }
}

async fn sort_title_of(item: &Item) -> laravel::Result<Option<String>> {
    Ok(Item::find_or_fail(item.id).await?.sort_title)
}

#[laravel::test]
async fn a_type_sorts_by_its_title_then_its_subtitle_until_it_has_an_order_of_its_own(
    app: Application,
) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    library
        .save_header(
            &path_of("item", library.books.id),
            json!([
                { "title": [{ "property": "title" }], "subtitle": [{ "property": "year" }] },
                { "title": [{ "property": "title" }] },
            ]),
        )
        .await
        .assert_redirect();
    library.book(json!({ "title": "Dune, Tome 11" })).await?;
    library.book(json!({ "year": 1 })).await?;
    library.book(json!({ "title": "dune, tome 9", "year": 1980 })).await?;
    library.book(json!({ "title": "Dune, Tome 9", "year": 200 })).await?;
    library.book(json!({ "title": "Asimov" })).await?;
    let default = ["Asimov", "Dune, Tome 9", "dune, tome 9", "Dune, Tome 11", ""];
    assert_eq!(library.sorted().await?, default);
    assert_eq!(
        library.titles("/?sort=title&direction=desc").await?,
        ["Dune, Tome 11", "dune, tome 9", "Dune, Tome 9", "Asimov", ""]
    );

    library
        .sort_books(json!([["year"], ["title"]]))
        .await
        .assert_redirect_to("/item-types");
    let by_year = ["", "Dune, Tome 9", "dune, tome 9", "Asimov", "Dune, Tome 11"];
    assert_eq!(library.sorted().await?, by_year);
    // Every item follows its own type.
    assert_eq!(library.titles("/?sort=title&direction=asc").await?, by_year);

    // Nothing left of the custom order, whatever the empty lines.
    library
        .sort_books(json!([[], []]))
        .await
        .assert_redirect_to("/item-types");
    assert_eq!(library.lines().await?, Value::Null);
    assert_eq!(library.sorted().await?, default);

    Ok(())
}

#[laravel::test]
async fn a_line_counts_only_when_all_its_properties_have_a_value(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    let dune = library.entity(&library.series, json!({ "name": "Dune" })).await?;
    let messiah = library
        .entity(&library.series, json!({ "name": "Dune Messiah" }))
        .await?;
    let untitled = library.entity(&library.series, json!({ "rank": 1 })).await?;
    library
        .sort_books(json!([["series", "volume"], [], ["title"], ["year"]]))
        .await
        .assert_redirect();
    assert_eq!(
        library.lines().await?,
        json!([["series", "volume"], ["title"], ["year"]])
    );

    let mut stored = Vec::new();
    for values in [
        json!({ "title": "Tenth", "series": [dune.id], "volume": 10, "year": 1985 }),
        json!({ "title": "Second", "series": [dune.id], "volume": 2, "year": 1969 }),
        json!({ "title": "Other", "series": [messiah.id], "volume": 1 }),
        // Between the series: neither has both.
        json!({ "title": "Dune 3", "series": [dune.id], "year": 1976 }),
        json!({ "title": "Alone", "volume": 1, "year": 1950 }),
        // An entity without a title has nothing to sort by.
        json!({ "title": "Zero", "series": [untitled.id], "volume": 1 }),
        json!({}),
    ] {
        stored.push(library.book(values).await?.sort_title);
    }
    let parts = |parts: &[&str]| Some(parts.join("\t"));
    assert_eq!(
        stored,
        [
            parts(&["Dune", "", "10", "Tenth", "1985"]),
            parts(&["Dune", "", "2", "Second", "1969"]),
            parts(&["Dune Messiah", "", "1", "Other"]),
            parts(&["Dune 3", "1976"]),
            parts(&["Alone", "1950"]),
            parts(&["Zero"]),
            None,
        ]
    );
    assert_eq!(
        library.sorted().await?,
        ["Alone", "Second", "Tenth", "Dune 3", "Other", "Zero", ""]
    );

    // Without any complete line, the title of the header applies.
    library.sort_books(json!([["year", "volume"]])).await.assert_redirect();
    let without = library.book(json!({ "title": "Default", "year": 1950 })).await?;
    assert_eq!(without.sort_title, parts(&["Default"]));

    Ok(())
}

#[laravel::test]
async fn each_kind_is_in_its_own_order(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    let title = id_of(&library.books.properties().get().await?, "title");
    for (slug, in_order) in [
        // Decimals can be stored, even if no form accepts them.
        (
            "volume",
            json!([i64::MIN, -10, -2, -1.5, -1.25, 0, 0.5, 1, 1.25, 1.5, 2, 10, i64::MAX]),
        ),
        (
            "bought",
            json!(["0850", "1965", "1965-08", "1965-08-01", "1965-08-12", "1965-12", "1966"]),
        ),
        ("read", json!([false, true])),
        (
            "title",
            json!(["10", "Élan 2", "elan 10", "elan 10 b", "Elan-3", "Zoé"]),
        ),
    ] {
        Item::query().delete().await?;
        library.sort_books(json!([[slug]])).await.assert_redirect();
        let property = id_of(&library.books.properties().get().await?, slug);
        let in_order = in_order.as_array().expect("values");
        // Added from the last to the first.
        for (place, value) in in_order.iter().enumerate().rev() {
            let mut values = std::collections::BTreeMap::from([(title, json!(format!("{place:02}")))]);
            values.insert(property, value.clone());
            create!(Item::factory() { user_id: library.admin.id, item_type_id: library.books.id, values }).await?;
        }
        // The changes of the type write what is stored.
        library.sort_books(json!([])).await.assert_redirect();
        library.sort_books(json!([[slug]])).await.assert_redirect();

        for (direction, reversed) in [("asc", false), ("desc", true)] {
            let path = format!("/collection/books?sort=title&direction={direction}");
            let response = library.app.get(&path).acting_as(&library.admin).await;
            let items = response.assert_inertia().prop("items").expect("a list")["data"].clone();
            let mut listed: Vec<Value> = items
                .as_array()
                .expect("a list")
                .iter()
                .map(|item| item["values"][property.to_string()].clone())
                .collect();
            if reversed {
                listed.reverse();
            }
            assert_eq!(&listed, in_order, "{slug} {direction}");
        }
    }

    Ok(())
}

#[laravel::test]
async fn items_follow_the_sort_titles_of_the_entities_they_link_to(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    let old = library
        .entity(&library.universes, json!({ "name": "Old", "rank": 1 }))
        .await?;
    let new = library
        .entity(&library.universes, json!({ "name": "New", "rank": 2 }))
        .await?;
    let first = library
        .entity(&library.series, json!({ "name": "Zeta", "linked": [old.id] }))
        .await?;
    let second = library
        .entity(&library.series, json!({ "name": "Alpha", "linked": [new.id] }))
        .await?;
    library
        .sort_books(json!([["series", "volume"]]))
        .await
        .assert_redirect();
    library
        .book(json!({ "title": "Zeta 1", "series": [first.id], "volume": 1 }))
        .await?;
    library
        .book(json!({ "title": "Alpha 1", "series": [second.id], "volume": 1 }))
        .await?;
    let by_property = "/collection/books?sort=series&direction=asc";
    update!(ItemTypeProperty::query().filter(ItemTypeProperty::slug.eq("series")) { sortable: true }).await?;
    assert_eq!(library.sorted().await?, ["Alpha 1", "Zeta 1"]);

    // By the universe of the series, which sorts by its name, then by its rank.
    library
        .sort_entities(&library.series, json!([["linked"], ["name"]]))
        .await
        .assert_redirect_to("/entity-types");
    assert_eq!(library.sorted().await?, ["Alpha 1", "Zeta 1"]);
    library
        .sort_entities(&library.universes, json!([["rank"]]))
        .await
        .assert_redirect();
    assert_eq!(library.sorted().await?, ["Zeta 1", "Alpha 1"]);
    assert_eq!(library.titles(by_property).await?, ["Zeta 1", "Alpha 1"]);

    // Its title stays: only what it sorts by changes, and reaches the books through the series.
    let logged = activities().await?.len();
    library.edit(&old, json!({ "name": "Old", "rank": 3 })).await?;
    assert_eq!(library.sorted().await?, ["Alpha 1", "Zeta 1"]);
    assert_eq!(library.titles(by_property).await?, ["Alpha 1", "Zeta 1"]);
    assert_eq!(activities().await?.len(), logged + 1);

    // The lists of entities, and the choice of one, are in the same order.
    let names = async |path: &str| -> Vec<Value> {
        let response = library.app.get(path).acting_as(&library.admin).await;
        let entities = if path.contains("options") {
            response.assert_ok().json()["entities"].clone()
        } else {
            response.assert_inertia().prop("entities").expect("a list")["data"].clone()
        };

        entities
            .as_array()
            .expect("a list")
            .iter()
            .map(|entity| entity["id"].clone())
            .collect()
    };
    for path in ["/entities/series", "/entities/series/options"] {
        assert_eq!(names(path).await, [json!(second.id), json!(first.id)], "{path}");
    }
    for path in ["/entities/universes", "/entities/universes/options"] {
        assert_eq!(names(path).await, [json!(new.id), json!(old.id)], "{path}");
    }
    library
        .sort_entities(&library.series, json!([]))
        .await
        .assert_redirect();
    assert_eq!(names("/entities/series").await, [json!(second.id), json!(first.id)]);

    Ok(())
}

#[laravel::test]
async fn a_sort_title_follows_the_default_one_of_an_entity_and_its_subtitle(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    let old = library.entity(&library.universes, json!({ "name": "Old" })).await?;
    let dune = library
        .entity(&library.series, json!({ "name": "Dune", "linked": [old.id] }))
        .await?;
    let namesake = library.entity(&library.series, json!({ "name": "Other" })).await?;
    library
        .sort_books(json!([["series", "volume"]]))
        .await
        .assert_redirect();
    let book = library
        .book(json!({ "title": "Book", "series": [dune.id], "volume": 1 }))
        .await?;
    let other = library
        .book(json!({ "title": "Other", "series": [namesake.id], "volume": 2 }))
        .await?;
    assert_eq!(book.sort_title.as_deref(), Some("Dune\t\t1"));

    library
        .save_header(
            &path_of("entity", library.series.id),
            json!([
                { "title": [{ "property": "name" }], "subtitle": [{ "property": "linked" }] },
                { "title": [{ "property": "name" }] },
            ]),
        )
        .await
        .assert_redirect();
    assert_eq!(sort_title_of(&book).await?.as_deref(), Some("Dune\tOld\t\t1"));
    library.edit(&old, json!({ "name": "1984" })).await?;
    assert_eq!(sort_title_of(&book).await?.as_deref(), Some("Dune\t1984\t\t1"));

    // A namesake whose subtitle would sort among the volumes keeps its books apart.
    library
        .app
        .put(format!("/entities/{}", namesake.id))
        .acting_as(&library.admin)
        .json({
            let mut form = form(&library.series.properties().get().await?, &json!({ "name": "Dune" }));
            form["accept_duplicate"] = json!(true);
            form
        })
        .await
        .assert_redirect();
    assert_eq!(sort_title_of(&other).await?.as_deref(), Some("Dune\t\t2"));
    library
        .book(json!({ "title": "Last", "series": [namesake.id], "volume": 5000 }))
        .await?;
    assert_eq!(library.sorted().await?, ["Other", "Last", "Book"]);

    Ok(())
}

#[laravel::test]
async fn a_sort_title_takes_each_fitting_property_once(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    let logged = activities().await?.len();
    for (lines, field, message) in [
        // The empty lines don't count, as on the page.
        (json!([[], ["title", "summary"]]), "sort_title.0.1", "errors.invalid"),
        (json!([["title"], ["site"]]), "sort_title.1.0", "errors.invalid"),
        (json!([["also-in"]]), "sort_title.0.0", "errors.invalid"),
        (json!([["unknown"]]), "sort_title.0.0", "errors.invalid"),
        (
            json!([["title"], ["year", "title"]]),
            "sort_title.1.1",
            "errors.sort_title_property_twice",
        ),
    ] {
        library
            .sort_books(lines)
            .await
            .assert_invalid_messages(&[(field, message)]);
    }
    assert_eq!(library.lines().await?, Value::Null);
    assert_eq!(activities().await?.len(), logged);

    Ok(())
}

#[laravel::test]
async fn sort_titles_that_need_each_other_are_refused(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    create!(library.universes.properties() {
        label: "Best series", slug: "best", kind: PropertyKind::Entity, required: false,
        linked_entity_type_id: Some(library.series.id), position: 8,
    })
    .await?;
    let sequel = create!(library.series.properties() {
        label: "Sequel", slug: "sequel", kind: PropertyKind::Entity, required: false,
        linked_entity_type_id: Some(library.series.id), position: 8,
    })
    .await?;

    library
        .sort_entities(&library.series, json!([["name"], ["sequel"]]))
        .await
        .assert_invalid_messages(&[("sort_title.1.0", "errors.sort_title_own_type?names=Sequel")]);
    library
        .sort_entities(&library.series, json!([["linked"]]))
        .await
        .assert_redirect();
    library
        .sort_entities(&library.universes, json!([["name"], ["rank", "best"]]))
        .await
        .assert_invalid_messages(&[("sort_title.1.1", "errors.sort_title_loop?names=Best+series")]);
    assert_eq!(EntityType::find_or_fail(library.universes.id).await?.sort_title, None);

    // Nor through a property that starts to link to the other type.
    let places = entity_type("places", None).await?;
    update!(EntityTypeProperty::query().filter(EntityTypeProperty::slug.eq("best")) {
        linked_entity_type_id: Some(places.id)
    })
    .await?;
    library
        .sort_entities(&library.universes, json!([["best"]]))
        .await
        .assert_redirect();
    let properties = library
        .universes
        .properties()
        .order_by(EntityTypeProperty::position)
        .get()
        .await?;
    let mut fields = serde_json::to_value(&properties)?;
    fields[2]["entity_type_id"] = json!(library.series.id);
    library
        .put(
            &format!("{}/properties", path_of("entity", library.universes.id)),
            json!({ "properties": fields }),
        )
        .await
        .assert_invalid_messages(&[(
            "properties.2.entity_type_id",
            "errors.sort_title_loop?names=Best+series",
        )]);

    // One that becomes of its own type leaves.
    let mut fields = serde_json::to_value(&properties)?;
    fields[2]["entity_type_id"] = json!(library.universes.id);
    library
        .put(
            &format!("{}/properties", path_of("entity", library.universes.id)),
            json!({ "properties": fields }),
        )
        .await
        .assert_redirect();
    assert_eq!(EntityType::find_or_fail(library.universes.id).await?.sort_title, None);
    assert!(sequel.links_to_own_type());

    Ok(())
}

#[laravel::test]
async fn a_property_that_no_longer_fits_leaves_the_order(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    let dune = library.entity(&library.series, json!({ "name": "Dune" })).await?;
    let path = format!("{}/properties", path_of("item", library.books.id));
    library
        .sort_books(json!([["series", "volume"], ["title"], ["year"]]))
        .await
        .assert_redirect();
    let book = library.book(json!({ "title": "Book", "series": [dune.id] })).await?;
    assert_eq!(book.sort_title.as_deref(), Some("Book"));

    // Deleted: its line is now complete.
    let mut fields = library.fields().await?;
    fields.retain(|field| field["slug"] != "volume" && field["slug"] != "year");
    library
        .put(&path, json!({ "properties": fields }))
        .await
        .assert_redirect();
    assert_eq!(library.lines().await?, json!([["series"], ["title"]]));
    assert_eq!(sort_title_of(&book).await?.as_deref(), Some("Dune\t\tBook"));

    // Several entities have no single order.
    let mut fields = library.fields().await?;
    fields[1]["multiple"] = json!(true);
    library
        .put(&path, json!({ "properties": fields }))
        .await
        .assert_redirect();
    assert_eq!(library.lines().await?, json!([["title"]]));
    assert_eq!(sort_title_of(&book).await?.as_deref(), Some("Book"));

    // None is left: the default comes back.
    library.sort_books(json!([["read"]])).await.assert_redirect();
    let mut fields = library.fields().await?;
    fields.retain(|field| field["slug"] != "read");
    library
        .put(&path, json!({ "properties": fields }))
        .await
        .assert_redirect();
    assert_eq!(library.lines().await?, Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_shared_property_that_no_longer_fits_leaves_the_order_of_every_type(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    let mut fields = library.fields().await?;
    fields[3]["share"] = json!(true);
    library
        .put(
            &format!("{}/properties", path_of("item", library.books.id)),
            json!({ "properties": fields }),
        )
        .await
        .assert_redirect();
    library.sort_books(json!([["year"], ["title"]])).await.assert_redirect();
    let book = library.book(json!({ "title": "Book" })).await?;

    let shared = SharedProperty::query().first_or_fail().await?;
    library
        .put(
            &format!("/item-types/shared-properties/{}", shared.id),
            json!({ "property": { "label": "year", "slug": "year", "kind": "long_text" } }),
        )
        .await
        .assert_redirect();
    assert_eq!(library.lines().await?, json!([["title"]]));
    assert_eq!(sort_title_of(&book).await?.as_deref(), Some("Book"));

    Ok(())
}

#[laravel::test]
async fn only_those_who_manage_the_types_change_a_sort_title_and_the_log_has_it(
    app: Application,
) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    let user = User::factory().create().await?;
    for (owner, id, slug) in [
        ("item", library.books.id, "title"),
        ("entity", library.series.id, "name"),
    ] {
        let path = format!("{}/sort-title", path_of(owner, id));
        let body = json!({ "sort_title": [[slug]] });
        library.app.put(&path).json(body.clone()).await.assert_unauthorized();
        library
            .app
            .put(&path)
            .acting_as(&user)
            .json(body.clone())
            .await
            .assert_forbidden();

        library.put(&path, body.clone()).await.assert_redirect();
        let entry = last_activity().await?;
        assert_eq!(entry.subject_type.as_deref(), Some(format!("{owner}_type").as_str()));
        assert_eq!(entry.attribute_changes["old"], json!({ "sort_title": null }));
        assert_eq!(
            entry.attribute_changes["attributes"]["sort_title"]
                .as_array()
                .map(Vec::len),
            Some(1)
        );

        let logged = activities().await?.len();
        library.put(&path, body).await.assert_redirect();
        assert_eq!(activities().await?.len(), logged);
    }

    Ok(())
}

#[laravel::test]
async fn the_longest_sort_title_fits_in_an_index(app: Application) -> laravel::Result<()> {
    let library = Library::new(app).await?;
    // Four bytes each, that no compression makes shorter.
    let long = |seed: u32| -> String {
        (0..255_u32)
            .filter_map(|place| char::from_u32(0x20000 + (place * 7919 + seed * 104_729) % 40_000))
            .collect()
    };
    let mut lines = vec![json!(["title"])];
    let mut values = json!({ "title": long(0) });
    for number in 1..6 {
        let slug = format!("text-{number}");
        create!(library.books.properties() {
            label: slug.clone(), slug: slug.clone(), kind: PropertyKind::Text, required: false, position: 20 + number,
        })
        .await?;
        lines.push(json!([slug]));
        values[&slug] = json!(long(number.unsigned_abs()));
    }
    library.sort_books(json!(lines)).await.assert_redirect();

    let book = library.book(values).await?;
    let stored = book.sort_title.expect("a sort title");
    assert!((2_490..=2_500).contains(&stored.len()), "{}", stored.len());

    Ok(())
}

fn migrated() -> Application {
    app::testing::committing("migrated")
}

/// `Titles` reads the types with the columns of today: only the last migration that adds some can fill the titles of an
/// installation that has data. When this fails, move the fill of the former one to the new one.
#[laravel::test(app = migrated)]
async fn an_installation_with_data_migrates_from_before_the_titles_were_stored(
    app: Application,
) -> laravel::Result<()> {
    let schema = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/before-sort-lists.sql");
    app.command(&format!("migrate:fresh --force --schema-path {schema}"))
        .await
        .assert_successful();

    let titles = Item::query().order_by(Item::sort_title).get().await?;
    let titles: Vec<_> = titles
        .iter()
        .map(|item| (item.title.as_deref(), item.sort_title.as_deref()))
        .collect();
    assert_eq!(
        titles,
        [
            (Some("Dune, Tome 9"), Some("Dune, Tome 9")),
            (Some("Dune, Tome 10"), Some("Dune, Tome 10\tFrank Herbert")),
        ]
    );
    let author = Entity::query().first_or_fail().await?;
    assert_eq!(author.sort_title.as_deref(), Some("Frank Herbert"));
    assert!(!EntityType::find_or_fail(author.entity_type_id).await?.has_page);

    Ok(())
}
