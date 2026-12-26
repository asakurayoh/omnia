//! The links between the items of a user, through a property of the `item` kind: who can link to what, what both sides
//! of a two-way link show, what the links prevent, and what goes with an item or a type.

use app::models::{
    Header, HeaderEntry, HeaderTemplate, Item, ItemLink, ItemType, ItemTypeProperty, PropertyKind, PropertyValues,
    SharedProperty, User,
};
use app::testing::{activities, last_activity};
use laravel::model::{create, update};
use laravel::str::{self, Ulid};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Map, Value, json};

/// A type whose items have a Title, which is also the title of its header.
async fn item_type(plural: &str) -> laravel::Result<ItemType> {
    let mut item_type = create!(ItemType::factory() {
        singular: plural.trim_end_matches('s'),
        plural,
        slug: plural.to_lowercase(),
        position: i32::try_from(ItemType::query().count().await?)?,
    })
    .await?;
    let title = create!(item_type.properties() {
        label: "Title",
        slug: "title",
        kind: PropertyKind::Text,
        required: false,
        position: 0,
    })
    .await?;
    let entry = HeaderEntry {
        property: title.id,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
        fields: Vec::new(),
    };
    update!(item_type {
        header: Header {
            templates: vec![HeaderTemplate {
                title: vec![entry],
                subtitle: Vec::new(),
            }],
            ..Header::default()
        },
    })
    .await?;

    Ok(item_type)
}

async fn properties(item_type: &ItemType) -> laravel::Result<Vec<ItemTypeProperty>> {
    item_type.properties().order_by(ItemTypeProperty::position).get().await
}

/// The property of a type with this slug.
async fn property(item_type: &ItemType, slug: &str) -> laravel::Result<ItemTypeProperty> {
    item_type
        .properties()
        .filter(ItemTypeProperty::slug.eq(slug))
        .first_or_fail()
        .await
}

/// The properties of the type as its form sends them, without `slug`, then `added`.
async fn sent_properties(item_type: &ItemType, without: &str, added: &[Value]) -> laravel::Result<Value> {
    let mut sent: Vec<Value> = properties(item_type)
        .await?
        .into_iter()
        .filter(|property| property.slug != without)
        .map(|property| json!(property))
        .collect();
    sent.extend_from_slice(added);

    Ok(json!({ "properties": sent }))
}

fn link_property(label: &str, types: &Value, changes: &Value) -> Value {
    let mut property = json!({
        "label": label,
        "slug": label.to_lowercase().replace(' ', "-"),
        "kind": "item",
        "required": false,
        "multiple": true,
        "linked_item_types": types,
    });
    for (key, value) in changes.as_object().expect("the changes are an object") {
        property[key] = value.clone();
    }

    property
}

async fn put_properties(app: &Application, admin: &User, item_type: &ItemType, sent: Value) -> TestResponse {
    app.put(format!("/item-types/{}/properties", item_type.id))
        .acting_as(admin)
        .json(sent)
        .await
}

/// Add a property to the type.
async fn add_property(app: &Application, admin: &User, item_type: &ItemType, added: Value) -> laravel::Result<()> {
    put_properties(app, admin, item_type, sent_properties(item_type, "", &[added]).await?)
        .await
        .assert_redirect_to("/item-types");

    Ok(())
}

/// Books and Films that share the two-way Sequel to, with Prequel to as its other label if asked. Films use it too when
/// `with_films`.
struct Series {
    admin: User,
    books: ItemType,
    films: ItemType,
    shared: SharedProperty,
    /// Sequel to, on a book.
    sequel: Ulid,
}

impl Series {
    async fn new(app: &Application, other_label: Option<&str>, with_films: bool) -> laravel::Result<Self> {
        let admin = User::factory().admin().create().await?;
        let (books, films) = (item_type("Books").await?, item_type("Films").await?);
        let types = json!([books.id, films.id]);
        let changes = json!({ "share": true, "two_way": true, "other_label": other_label });
        add_property(app, &admin, &books, link_property("Sequel to", &types, &changes)).await?;
        let shared = SharedProperty::query().first_or_fail().await?;
        if with_films {
            add_property(app, &admin, &films, json!({ "shared_property_id": shared.id })).await?;
        }

        Ok(Self {
            sequel: property(&books, "sequel-to").await?.id,
            admin,
            books,
            films,
            shared,
        })
    }

    fn other(&self) -> String {
        format!("{}.other", self.sequel)
    }
}

/// An item of the user without any link, with its title.
async fn item(user: &User, item_type: &ItemType, title: &str) -> laravel::Result<Item> {
    let property = property(item_type, "title").await?;

    create!(Item::factory() {
        user_id: user.id,
        item_type_id: item_type.id,
        values: PropertyValues::from([(property.id, json!(title))]),
        title: Some(title.to_string()),
        sort_title: Some(title.to_string()),
    })
    .await
}

/// Save the item as its form does: its own values with these links.
async fn save(app: &Application, user: &User, item: &Item, links: Value) -> TestResponse {
    let mut values = json!(item.values);
    for (field, ids) in links.as_object().expect("the links are an object") {
        values[field] = ids.clone();
    }

    app.put(format!("/items/{}", item.id))
        .acting_as(user)
        .json(json!({ "values": values }))
        .await
}

/// What the page of an item has.
async fn page(app: &Application, user: &User, item: &Item) -> Map<String, Value> {
    app.get(format!("/items/{}", item.id))
        .acting_as(user)
        .await
        .assert_ok()
        .assert_inertia()
        .page()
        .props
        .clone()
}

/// The links that the page of an item shows in a field.
async fn links(app: &Application, user: &User, item: &Item, field: impl ToString) -> Value {
    page(app, user, item).await["item"]["values"][field.to_string()].clone()
}

async fn options(app: &Application, user: &User, query: &str) -> Vec<Value> {
    app.get(format!("/items/options?{query}"))
        .acting_as(user)
        .await
        .assert_ok()
        .json()
        .as_array()
        .cloned()
        .expect("a list")
}

fn titles(options: &[Value]) -> Vec<&str> {
    options.iter().filter_map(|option| option["title"].as_str()).collect()
}

#[laravel::test]
async fn a_one_way_link_shows_only_on_the_item_that_has_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Books").await?;
    add_property(
        &app,
        &admin,
        &books,
        link_property("Sequel to", &json!([books.id]), &json!({})),
    )
    .await?;
    let sequel = property(&books, "sequel-to").await?.id;
    let (dune, messiah) = (
        item(&admin, &books, "Dune").await?,
        item(&admin, &books, "Dune Messiah").await?,
    );

    save(&app, &admin, &messiah, json!({ sequel.to_string(): [dune.id] }))
        .await
        .assert_redirect();

    let shown = page(&app, &admin, &messiah).await;
    assert_eq!(shown["item"]["values"][sequel.to_string()], json!([dune.id]));
    assert_eq!(
        shown["linkedItems"][dune.id.to_string()],
        json!({ "title": "Dune", "singular": "Book" })
    );
    assert_eq!(links(&app, &admin, &dune, sequel).await, Value::Null);
    // Only the one that has it.
    assert_eq!(
        page(&app, &admin, &dune).await["item"]["linked_by"],
        json!([messiah.id])
    );
    assert_eq!(page(&app, &admin, &messiah).await["item"]["linked_by"], json!([]));

    // The lists have them too.
    app.get("/collection/books")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals(&format!("items.data.0.values.{sequel}"), json!([dune.id]))
        .equals(&format!("linkedItems.{}.title", dune.id), "Dune");

    Ok(())
}

#[laravel::test]
async fn a_two_way_link_shows_on_both_items_under_its_two_labels(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, Some("Prequel to"), false).await?;
    let (admin, books) = (&series.admin, &series.books);
    let dune = item(admin, books, "Dune").await?;
    let messiah = item(admin, books, "Dune Messiah").await?;
    let children = item(admin, books, "Children of Dune").await?;
    let edited = Item::find_or_fail(dune.id).await?.updated_at;
    app.travel(1.hours());

    // One side each.
    save(
        &app,
        admin,
        &messiah,
        json!({ series.sequel.to_string(): [dune.id], series.other(): [children.id] }),
    )
    .await
    .assert_redirect();

    assert_eq!(links(&app, admin, &dune, series.sequel).await, Value::Null);
    assert_eq!(links(&app, admin, &dune, series.other()).await, json!([messiah.id]));
    assert_eq!(links(&app, admin, &children, series.sequel).await, json!([messiah.id]));
    // It isn't an edit of the other item, but it is one of the item saved.
    assert_eq!(Item::find_or_fail(dune.id).await?.updated_at, edited);
    assert!(Item::find_or_fail(messiah.id).await?.updated_at > edited);

    // Removed from the other side.
    save(
        &app,
        admin,
        &dune,
        json!({ series.sequel.to_string(): null, series.other(): null }),
    )
    .await
    .assert_redirect();
    assert_eq!(links(&app, admin, &messiah, series.sequel).await, Value::Null);
    assert_eq!(links(&app, admin, &messiah, series.other()).await, json!([children.id]));

    Ok(())
}

#[laravel::test]
async fn with_one_label_both_items_have_the_link_in_the_same_field(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, None, false).await?;
    let (admin, books) = (&series.admin, &series.books);
    let (first, second) = (item(admin, books, "First").await?, item(admin, books, "Second").await?);
    let third = item(admin, books, "Third").await?;

    save(&app, admin, &first, json!({ series.sequel.to_string(): [second.id] }))
        .await
        .assert_redirect();
    assert_eq!(links(&app, admin, &second, series.sequel).await, json!([first.id]));

    // Kept from the other side, in the order of each item, without a second row.
    save(
        &app,
        admin,
        &second,
        json!({ series.sequel.to_string(): [third.id, first.id] }),
    )
    .await
    .assert_redirect();
    assert_eq!(ItemLink::query().count().await?, 2);
    assert_eq!(
        links(&app, admin, &second, series.sequel).await,
        json!([third.id, first.id])
    );
    assert_eq!(links(&app, admin, &first, series.sequel).await, json!([second.id]));

    save(&app, admin, &first, json!({ series.sequel.to_string(): null }))
        .await
        .assert_redirect();
    assert_eq!(links(&app, admin, &second, series.sequel).await, json!([third.id]));

    // There is no other side to write to.
    save(&app, admin, &first, json!({ series.other(): [second.id] }))
        .await
        .assert_invalid(&[&format!("values.{}", series.other())]);

    Ok(())
}

#[laravel::test]
async fn a_link_shows_on_the_other_side_once_its_type_uses_the_property(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, Some("Prequel to"), false).await?;
    let admin = &series.admin;
    let book = item(admin, &series.books, "Dune Messiah").await?;
    let film = item(admin, &series.films, "Dune").await?;
    save(&app, admin, &book, json!({ series.sequel.to_string(): [film.id] }))
        .await
        .assert_redirect();
    let shown = page(&app, admin, &film).await;
    assert_eq!(shown["item"]["values"].as_object().map(Map::len), Some(1));

    add_property(
        &app,
        admin,
        &series.films,
        json!({ "shared_property_id": series.shared.id }),
    )
    .await?;

    // The form of the film was open before.
    save(&app, admin, &film, json!({})).await.assert_redirect();
    let on_films = property(&series.films, "sequel-to").await?.id;
    assert_eq!(
        links(&app, admin, &film, format!("{on_films}.other")).await,
        json!([book.id])
    );

    Ok(())
}

#[laravel::test]
async fn an_item_only_links_to_the_users_other_items_of_the_chosen_types(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other = User::factory().create().await?;
    let (books, films) = (item_type("Books").await?, item_type("Films").await?);
    let property_of_books = link_property("Sequel to", &json!([books.id]), &json!({}));
    add_property(&app, &admin, &books, property_of_books).await?;
    let sequel = property(&books, "sequel-to").await?.id;
    let messiah = item(&admin, &books, "Dune Messiah").await?;
    let theirs = item(&other, &books, "A secret title").await?;
    let film = item(&admin, &films, "Dune").await?;
    let gone = item(&admin, &books, "Gone").await?;
    gone.clone().delete().await?;

    // Every refusal is the same, so that nobody learns whether an item exists. Administrators included.
    let mut refusals = Vec::new();
    for id in [
        json!(theirs.id),
        json!(gone.id),
        json!(film.id),
        json!(messiah.id),
        json!("x"),
        json!(3),
    ] {
        let refusal = app
            .put(format!("/items/{}", messiah.id))
            .acting_as(&admin)
            .header("Accept", "application/json")
            .json(json!({ "values": { sequel.to_string(): [id] } }))
            .await
            .assert_unprocessable()
            .json();
        refusals.push(refusal["errors"].clone());
    }
    assert_eq!(refusals[0], json!({ format!("values.{sequel}.0"): ["errors.invalid"] }));
    assert!(refusals.iter().all(|refusal| *refusal == refusals[0]), "{refusals:?}");

    // Nor when adding, whose copy can't come from someone else's either.
    app.post("/items")
        .acting_as(&other)
        .json(json!({
            "item_type_id": books.id,
            "values": { sequel.to_string(): [messiah.id] },
            "copy_links_from": messiah.id,
        }))
        .await
        .assert_invalid(&[&format!("values.{sequel}.0")]);
    let twice = json!({ sequel.to_string(): [gone.id, gone.id] });
    save(&app, &admin, &messiah, twice)
        .await
        .assert_invalid(&[&format!("values.{sequel}.0"), &format!("values.{sequel}.1")]);
    save(&app, &admin, &messiah, json!({ sequel.to_string(): "x" }))
        .await
        .assert_invalid(&[&format!("values.{sequel}")]);
    assert_eq!(ItemLink::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_search_finds_only_the_users_items_of_the_types(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other = User::factory().create().await?;
    let (books, films) = (item_type("Books").await?, item_type("Films").await?);
    let property_of_books = |label: &str, types: &Value| link_property(label, types, &json!({}));
    add_property(
        &app,
        &admin,
        &books,
        property_of_books("Books only", &json!([books.id])),
    )
    .await?;
    add_property(
        &app,
        &admin,
        &books,
        property_of_books("Both", &json!([books.id, films.id])),
    )
    .await?;
    add_property(&app, &admin, &books, property_of_books("Everything", &json!("all"))).await?;
    let records = item_type("Records").await?;
    let messiah = item(&admin, &books, "Dune Messiah").await?;
    item(&admin, &books, "Dune").await?;
    item(&admin, &films, "Dune, the film").await?;
    item(&admin, &records, "Dune, the record").await?;
    item(&other, &books, "Dune, someone else's").await?;

    let of_books = property(&books, "books-only").await?.id;
    let of_both = property(&books, "both").await?.id;
    let of_all = property(&books, "everything").await?.id;
    let found = options(&app, &admin, &format!("property={of_books}&search=dune")).await;
    assert_eq!(titles(&found), ["Dune", "Dune Messiah"]);
    assert_eq!(
        found[1],
        json!({ "id": messiah.id, "title": "Dune Messiah", "singular": "Book" })
    );
    let found = options(&app, &admin, &format!("property={of_both}&search=DÛNE")).await;
    assert_eq!(titles(&found), ["Dune", "Dune Messiah", "Dune, the film"]);
    // Those of a type added later included, without the item itself.
    let found = options(&app, &admin, &format!("property={of_all}&except[]={}", messiah.id)).await;
    assert_eq!(titles(&found), ["Dune", "Dune, the film", "Dune, the record"]);
    let found = options(&app, &admin, &format!("property={of_all}&search=someone")).await;
    assert!(found.is_empty());

    for property in [
        property(&books, "title").await?.id.to_string(),
        "x".into(),
        messiah.id.to_string(),
    ] {
        app.get(format!("/items/options?property={property}"))
            .acting_as(&admin)
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn a_required_link_and_a_single_one_are_checked_with_the_values(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Books").await?;
    let changes = json!({ "required": true, "multiple": false });
    add_property(
        &app,
        &admin,
        &books,
        link_property("Edition of", &json!("all"), &changes),
    )
    .await?;
    let edition = property(&books, "edition-of").await?.id;
    let title = property(&books, "title").await?.id;
    let (first, second) = (
        item(&admin, &books, "First").await?,
        item(&admin, &books, "Second").await?,
    );

    // Both errors at once.
    app.post("/items")
        .acting_as(&admin)
        .json(json!({ "item_type_id": books.id, "values": { title.to_string(): 3 } }))
        .await
        .assert_invalid(&[&format!("values.{edition}"), &format!("values.{title}")]);
    save(
        &app,
        &admin,
        &first,
        json!({ edition.to_string(): [second.id, first.id] }),
    )
    .await
    .assert_invalid(&[&format!("values.{edition}")]);
    save(&app, &admin, &first, json!({ edition.to_string(): [second.id] }))
        .await
        .assert_redirect();

    // Deleting the other removes even a required link.
    app.delete(format!("/items/{}", second.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(links(&app, &admin, &first, edition).await, Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_copy_has_the_links_of_the_original(app: Application) -> laravel::Result<()> {
    // Films use the property, which links to them alone: a book has them as links, that no film could choose.
    let admin = User::factory().admin().create().await?;
    let (books, films) = (item_type("Books").await?, item_type("Films").await?);
    let changes = json!({ "share": true, "two_way": true, "other_label": "Adapted from" });
    add_property(
        &app,
        &admin,
        &books,
        link_property("Adapted as", &json!([films.id]), &changes),
    )
    .await?;
    let shared = SharedProperty::query().first_or_fail().await?;
    add_property(&app, &admin, &films, json!({ "shared_property_id": shared.id })).await?;
    let on_books = property(&books, "adapted-as").await?.id;
    let from = format!("{}.other", property(&films, "adapted-as").await?.id);
    let (book, film) = (item(&admin, &books, "Dune").await?, item(&admin, &films, "Dune").await?);
    save(&app, &admin, &book, json!({ on_books.to_string(): [film.id] }))
        .await
        .assert_redirect();
    // The film keeps it when it's saved again.
    save(&app, &admin, &film, json!({ from.clone(): [book.id] }))
        .await
        .assert_redirect();

    let copy = json!({ "item_type_id": films.id, "values": { from.clone(): [book.id] } });
    app.post("/items")
        .acting_as(&admin)
        .json(&copy)
        .await
        .assert_invalid(&[&format!("values.{from}.0")]);
    let mut copy = copy;
    copy["copy_links_from"] = json!(film.id);
    app.post("/items")
        .acting_as(&admin)
        .json(&copy)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("added.values", json!({ from.clone(): [book.id] }));

    let copy = Item::query().order_by(Item::id.desc()).first_or_fail().await?;
    assert_eq!(links(&app, &admin, &copy, &from).await, json!([book.id]));
    assert_eq!(links(&app, &admin, &book, on_books).await, json!([film.id, copy.id]));

    Ok(())
}

#[laravel::test]
async fn deleting_items_removes_the_links_and_logs_who_loses_one(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, Some("Prequel to"), false).await?;
    let (admin, books) = (&series.admin, &series.books);
    let dune = item(admin, books, "Dune").await?;
    let messiah = item(admin, books, "Dune Messiah").await?;
    let children = item(admin, books, "Children of Dune").await?;
    for (sequel, prequel) in [(&messiah, &dune), (&children, &messiah)] {
        let mut sent = json!({ series.sequel.to_string(): [prequel.id] });
        if sequel.id == children.id {
            // What the page has by then.
            assert_eq!(page(&app, admin, &messiah).await["item"]["linked_by"], json!([dune.id]));
            sent[series.other()] = json!([]);
        }
        save(&app, admin, sequel, sent).await.assert_redirect();
    }
    let selected = app
        .post("/items/selection")
        .acting_as(admin)
        .json(json!({ "ids": [messiah.id] }))
        .await
        .json();
    assert_eq!(selected[0]["linked_by"], json!([dune.id, children.id]));
    let before = activities().await?.len();

    app.delete(format!("/items/{}", messiah.id))
        .acting_as(admin)
        .await
        .assert_redirect();

    assert_eq!(ItemLink::query().count().await?, 0);
    let entries = &activities().await?[before..];
    let logged: Vec<_> = entries
        .iter()
        .map(|entry| {
            (
                entry.event.as_deref().unwrap_or_default(),
                entry.properties["links"].clone(),
            )
        })
        .collect();
    let change = |field: String| json!({ field: { "old": [messiah.id], "new": null } });
    assert_eq!(
        logged,
        [
            ("deleted", Value::Null),
            ("updated", change(series.other())),
            ("updated", change(series.sequel.to_string())),
        ]
    );
    // Its title outlives it.
    assert_eq!(
        entries[1].properties["items"][messiah.id.to_string()]["title"],
        "Dune Messiah"
    );

    // Several at once: only those that stay get an entry.
    save(&app, admin, &children, json!({ series.sequel.to_string(): [dune.id] }))
        .await
        .assert_redirect();
    let before = activities().await?.len();
    app.delete("/items/bulk")
        .acting_as(admin)
        .json(json!({ "ids": [dune.id, children.id] }))
        .await
        .assert_redirect();
    assert_eq!(activities().await?.len(), before + 2);
    assert_eq!(Item::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_two_way_link_is_in_the_history_of_both_items(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, Some("Prequel to"), false).await?;
    let (admin, books) = (&series.admin, &series.books);
    let (dune, messiah) = (
        item(admin, books, "Dune").await?,
        item(admin, books, "Dune Messiah").await?,
    );
    let sent = json!({ series.sequel.to_string(): [dune.id] });
    save(&app, admin, &messiah, sent.clone()).await.assert_redirect();

    let history = async |item: &Item| {
        app.get(format!("/items/{}/history", item.id))
            .acting_as(admin)
            .await
            .assert_ok()
            .json()["entries"]
            .clone()
    };
    let (of_messiah, of_dune) = (history(&messiah).await, history(&dune).await);
    for (entries, field, linked, title) in [
        (&of_messiah, series.sequel.to_string(), &dune, "Dune"),
        (&of_dune, series.other(), &messiah, "Dune Messiah"),
    ] {
        let properties = &entries[0]["properties"];
        // After its addition.
        assert_eq!(entries.as_array().map(Vec::len), Some(2));
        assert_eq!(entries[0]["changes"], json!({ "old": {}, "attributes": {} }));
        assert_eq!(entries[0]["event"], "updated");
        assert_eq!(properties["links"][&field], json!({ "old": null, "new": [linked.id] }));
        assert_eq!(properties["items"][linked.id.to_string()]["title"], title);
    }
    assert_eq!(of_dune[0]["properties"]["labels"][series.other()], "Prequel to");

    // Nothing changed.
    let before = activities().await?.len();
    save(&app, admin, &messiah, sent).await.assert_redirect();
    assert_eq!(activities().await?.len(), before);

    Ok(())
}

#[laravel::test]
async fn an_edit_of_several_items_leaves_the_links_alone(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, None, false).await?;
    let (admin, books) = (&series.admin, &series.books);
    let (dune, messiah) = (
        item(admin, books, "Dune").await?,
        item(admin, books, "Dune Messiah").await?,
    );
    save(&app, admin, &messiah, json!({ series.sequel.to_string(): [dune.id] }))
        .await
        .assert_redirect();
    let edit = |property: Ulid, value: Value| {
        app.put("/items/bulk")
            .acting_as(admin)
            .json(json!({ "ids": [dune.id, messiah.id], "property_id": property, "action": "replace", "value": value }))
    };

    edit(series.sequel, json!([dune.id]))
        .await
        .assert_invalid(&["property_id"]);
    edit(property(books, "title").await?.id, json!("Same"))
        .await
        .assert_redirect();

    assert_eq!(links(&app, admin, &dune, series.sequel).await, json!([messiah.id]));

    Ok(())
}

#[laravel::test]
async fn a_property_names_item_types_that_exist(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Books").await?;
    let missing = str::ulid();

    for (types, message) in [
        (Value::Null, "errors.required"),
        (json!([]), "errors.required"),
        (json!([missing]), "errors.invalid"),
    ] {
        let sent = sent_properties(&books, "", &[link_property("Sequel to", &types, &json!({}))]).await?;
        put_properties(&app, &admin, &books, sent)
            .await
            .assert_invalid(&["properties.1.linked_item_types"])
            .assert_invalid_messages(&[("properties.1.linked_item_types", message)]);
    }

    // Not two-way without being shared, never in a filter nor an order, and nothing of the other kinds.
    let changes = json!({
        "two_way": true, "other_label": "Prequel to", "filterable": true, "sortable": true,
        "link_value": { "label": "Role", "kind": "text" },
    });
    let types = json!([books.id, books.id]);
    add_property(&app, &admin, &books, link_property("Sequel to", &types, &changes)).await?;
    let saved = property(&books, "sequel-to").await?;
    assert_eq!(json!(saved.linked_item_types), json!([books.id]));
    assert!(!saved.two_way && saved.other_label.is_none() && saved.link_value.is_none());
    assert!(!saved.filterable && !saved.sortable && saved.multiple);

    // Nor in a title.
    app.put(format!("/item-types/{}/header", books.id))
        .acting_as(&admin)
        .json(json!({ "header": { "subtitle_position": "below", "templates": [{ "title": [{ "property": "sequel-to" }], "subtitle": [] }] } }))
        .await
        .assert_invalid(&["header.templates.0.title.0.property"]);

    Ok(())
}

#[laravel::test]
async fn an_entity_type_cannot_link_to_items(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let authors = app::models::EntityType::factory().create().await?;

    app.put(format!("/entity-types/{}/properties", authors.id))
        .acting_as(&admin)
        .json(json!({ "properties": [link_property("Books", &json!("all"), &json!({}))] }))
        .await
        .assert_invalid(&["properties.0.kind"]);

    Ok(())
}

#[laravel::test]
async fn a_two_way_property_takes_several_values_and_is_never_required(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let books = item_type("Books").await?;
    let changes = json!({ "share": true, "two_way": true, "multiple": false, "required": true });
    add_property(
        &app,
        &admin,
        &books,
        link_property("Sequel to", &json!("all"), &changes),
    )
    .await?;
    let saved = property(&books, "sequel-to").await?;
    assert!(saved.two_way && saved.multiple && !saved.required);

    let sent = json!({ "property": link_property("Sequel to", &json!("all"), &json!({
        "two_way": true, "other_label": "Sequel to",
    })) });
    app.put(format!(
        "/item-types/shared-properties/{}",
        saved.shared_property_id.expect("it's shared")
    ))
    .acting_as(&admin)
    .json(sent)
    .await
    .assert_invalid(&["property.other_label"]);

    Ok(())
}

/// Change the shared property of the series, as its dialog does.
async fn change_shared(app: &Application, series: &Series, changes: Value) -> TestResponse {
    let mut sent = json!(series.shared);
    for (key, value) in changes.as_object().expect("the changes are an object") {
        sent[key] = value.clone();
    }

    app.put(format!("/item-types/shared-properties/{}", series.shared.id))
        .acting_as(&series.admin)
        .json(json!({ "property": sent }))
        .await
}

#[laravel::test]
async fn once_items_are_linked_a_two_way_property_keeps_what_they_need(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, Some("Prequel to"), false).await?;
    let admin = &series.admin;
    let (dune, film) = (
        item(admin, &series.books, "Dune").await?,
        item(admin, &series.films, "Dune").await?,
    );
    let sharing = format!("/item-types/shared-properties/{}/sharing", series.shared.id);
    save(&app, admin, &dune, json!({ series.sequel.to_string(): [film.id] }))
        .await
        .assert_redirect();

    let (books, films) = (series.books.id, series.films.id);
    for (changes, field, message) in [
        (
            json!({ "two_way": false }),
            "two_way",
            "errors.shared_property_linked?names=Books",
        ),
        (
            json!({ "other_label": null }),
            "other_label",
            "errors.shared_property_linked?names=Books",
        ),
        (
            json!({ "linked_item_types": [books] }),
            "linked_item_types",
            "errors.shared_property_links_to_type?names=Books",
        ),
        (
            json!({ "kind": "text" }),
            "kind",
            "errors.shared_property_in_use?names=Books",
        ),
    ] {
        change_shared(&app, &series, changes)
            .await
            .assert_invalid_messages(&[(&format!("property.{field}"), message)]);
    }
    app.delete(&sharing)
        .acting_as(admin)
        .await
        .assert_invalid_messages(&[("shared_property", "errors.shared_property_two_way")]);
    let without = sent_properties(&series.books, "sequel-to", &[]).await?;
    put_properties(&app, admin, &series.books, without)
        .await
        .assert_invalid_messages(&[("properties", "errors.property_in_use")]);

    // Another text, more types, and a type that nothing links to.
    change_shared(
        &app,
        &series,
        json!({ "label": "Follows", "other_label": "Followed by", "linked_item_types": "all" }),
    )
    .await
    .assert_redirect_to("/item-types");
    change_shared(&app, &series, json!({ "linked_item_types": [films] }))
        .await
        .assert_redirect_to("/item-types");

    // The page says what prevents the rest.
    app.get("/item-types")
        .acting_as(admin)
        .await
        .assert_inertia()
        .equals(&format!("propertyItemCounts.{}", series.sequel), 1)
        .equals(
            &format!("linkedTypeItemCounts.{}", series.sequel),
            json!({ films.to_string(): 1 }),
        );

    // Without any link, all of it is possible again.
    save(
        &app,
        admin,
        &dune,
        json!({ series.sequel.to_string(): null, series.other(): null }),
    )
    .await
    .assert_redirect();
    change_shared(&app, &series, json!({ "other_label": null }))
        .await
        .assert_redirect_to("/item-types");
    app.delete(&sharing)
        .acting_as(admin)
        .await
        .assert_redirect_to("/item-types");
    let own = ItemTypeProperty::find_or_fail(series.sequel).await?;
    assert!(!own.two_way && own.multiple && own.shared_property_id.is_none());

    Ok(())
}

#[laravel::test]
async fn once_items_are_linked_a_property_of_a_type_keeps_what_they_need(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (books, films) = (item_type("Books").await?, item_type("Films").await?);
    let types = json!([books.id, films.id]);
    add_property(&app, &admin, &books, link_property("Sequel to", &types, &json!({}))).await?;
    let sequel = property(&books, "sequel-to").await?;
    let dune = item(&admin, &books, "Dune").await?;
    let (book, film) = (
        item(&admin, &books, "Messiah").await?,
        item(&admin, &films, "Dune").await?,
    );
    save(
        &app,
        &admin,
        &dune,
        json!({ sequel.id.to_string(): [book.id, film.id] }),
    )
    .await
    .assert_redirect();

    for (changes, field, message) in [
        (
            json!({ "share": true, "two_way": true }),
            "two_way",
            "errors.property_linked",
        ),
        (
            json!({ "linked_item_types": [books.id] }),
            "linked_item_types",
            "errors.property_links_to_type",
        ),
        (json!({ "multiple": false }), "multiple", "errors.property_has_several"),
    ] {
        let mut changed = link_property("Sequel to", &types, &changes);
        changed["id"] = json!(sequel.id);
        let sent = sent_properties(&books, "sequel-to", &[changed]).await?;
        put_properties(&app, &admin, &books, sent)
            .await
            .assert_invalid_messages(&[(&format!("properties.1.{field}"), message)]);
    }

    Ok(())
}

#[laravel::test]
async fn deleting_a_type_takes_it_off_the_properties_that_name_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other = User::factory().create().await?;
    let (books, films) = (item_type("Books").await?, item_type("Films").await?);
    let types = json!([books.id, films.id]);
    add_property(&app, &admin, &books, link_property("Sequel to", &types, &json!({}))).await?;
    add_property(
        &app,
        &admin,
        &films,
        link_property("Adapted from", &json!([films.id]), &json!({})),
    )
    .await?;
    let sequel = property(&books, "sequel-to").await?;
    let mut linking = Vec::new();
    for user in [&admin, &other] {
        let (book, film) = (item(user, &books, "Dune").await?, item(user, &films, "Dune").await?);
        save(&app, user, &book, json!({ sequel.id.to_string(): [film.id] }))
            .await
            .assert_redirect();
        linking.push(book);
    }
    app.get("/item-types")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("losingLinkCounts", json!({ films.id.to_string(): 2 }));

    app.delete(format!("/item-types/{}", films.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/item-types");

    let left = ItemTypeProperty::find_or_fail(sequel.id).await?;
    assert_eq!(json!(left.linked_item_types), json!([books.id]));
    assert_eq!(ItemLink::query().count().await?, 0);
    assert_eq!(links(&app, &admin, &linking[0], sequel.id).await, Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_type_that_a_property_links_to_alone_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (books, films) = (item_type("Books").await?, item_type("Films").await?);
    add_property(
        &app,
        &admin,
        &books,
        link_property("Adapted as", &json!([films.id]), &json!({})),
    )
    .await?;
    let delete = |item_type: &ItemType| app.delete(format!("/item-types/{}", item_type.id)).acting_as(&admin);

    delete(&films)
        .await
        .assert_invalid_messages(&[("item_type", "errors.item_type_in_use?names=Books")]);
    delete(&books).await.assert_redirect_to("/item-types");

    // A shared one that no type uses would link to nothing.
    app.post("/item-types/shared-properties")
        .acting_as(&admin)
        .json(json!({ "property": link_property("Sequel to", &json!([films.id]), &json!({ "two_way": true })) }))
        .await
        .assert_redirect_to("/item-types");
    delete(&films)
        .await
        .assert_invalid_messages(&[("item_type", "errors.item_type_in_shared_property?names=Sequel+to")]);

    // Unless only the deleted type uses it: it goes too, with the links.
    let shared = SharedProperty::query().first_or_fail().await?;
    add_property(&app, &admin, &films, json!({ "shared_property_id": shared.id })).await?;
    let sequel = property(&films, "sequel-to").await?.id;
    let (first, second) = (
        item(&admin, &films, "First").await?,
        item(&admin, &films, "Second").await?,
    );
    save(&app, &admin, &second, json!({ sequel.to_string(): [first.id] }))
        .await
        .assert_redirect();
    delete(&films).await.assert_redirect_to("/item-types");
    assert_eq!(
        SharedProperty::query().count().await? + ItemLink::query().count().await?,
        0
    );

    // With another type, it's taken off, which the log has once.
    let films = item_type("Films").await?;
    app.post("/item-types/shared-properties")
        .acting_as(&admin)
        .json(json!({ "property": link_property("Sequel to", &json!([films.id]), &json!({ "two_way": true })) }))
        .await
        .assert_redirect_to("/item-types");
    let shared = SharedProperty::query().first_or_fail().await?;
    let records = item_type("Records").await?;
    let changed = link_property("Sequel to", &json!([films.id, records.id]), &json!({ "two_way": true }));
    app.put(format!("/item-types/shared-properties/{}", shared.id))
        .acting_as(&admin)
        .json(json!({ "property": changed }))
        .await
        .assert_redirect_to("/item-types");
    delete(&films).await.assert_redirect_to("/item-types");
    let shared = SharedProperty::find_or_fail(shared.id).await?;
    assert_eq!(json!(shared.linked_item_types), json!([records.id]));
    assert_eq!(last_activity().await?.event.as_deref(), Some("deleted"));

    Ok(())
}

#[laravel::test]
async fn a_property_can_link_to_items_from_the_creation_of_its_type(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let films = item_type("Films").await?;

    app.post("/item-types")
        .acting_as(&admin)
        .json(json!({
            "singular": "Book", "plural": "Books", "gender": "masculine", "slug": "books",
            "properties": [
                { "label": "Title", "slug": "title", "kind": "text", "required": true },
                link_property("Adapted as", &json!([films.id]), &json!({})),
            ],
            "header": { "subtitle_position": "below", "templates": [{ "title": [{ "property": "title" }], "subtitle": [] }] },
            "layout": { "left": ["adapted-as"] },
        }))
        .await
        .assert_redirect_to("/item-types");

    let books = ItemType::query().order_by(ItemType::id.desc()).first_or_fail().await?;
    let adapted = property(&books, "adapted-as").await?;
    assert_eq!(adapted.kind, PropertyKind::Item);
    assert_eq!(books.layout.expect("a layout").left, [adapted.id]);

    Ok(())
}

#[laravel::test]
async fn links_have_no_chart_in_the_statistics(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, Some("Prequel to"), false).await?;
    let (admin, books) = (&series.admin, &series.books);
    let (dune, messiah) = (
        item(admin, books, "Dune").await?,
        item(admin, books, "Dune Messiah").await?,
    );
    save(&app, admin, &messiah, json!({ series.sequel.to_string(): [dune.id] }))
        .await
        .assert_redirect();

    app.get("/statistics/books")
        .acting_as(admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("charts", 0);

    Ok(())
}

#[laravel::test]
async fn an_item_added_from_the_statistics_keeps_its_links(app: Application) -> laravel::Result<()> {
    let series = Series::new(&app, Some("Prequel to"), false).await?;
    let (admin, books) = (&series.admin, &series.books);
    let dune = item(admin, books, "Dune").await?;

    app.post("/items")
        .acting_as(admin)
        .from("/statistics/books")
        .json(json!({ "item_type_id": books.id, "values": { series.sequel.to_string(): [dune.id] } }))
        .await
        .assert_redirect_to("/statistics/books");

    let added = Item::query().filter(Item::id.ne(dune.id)).first_or_fail().await?;
    assert_eq!(links(&app, admin, &added, series.sequel).await, json!([dune.id]));
    assert_eq!(links(&app, admin, &dune, series.other()).await, json!([added.id]));

    Ok(())
}
