//! What an AI assistant reads in a collection, and how it changes it: a review that saves nothing, then its
//! confirmation.

use std::io::Cursor;

use app::actions::images::ImageChange;
use app::actions::{assistant_reviews, items};
use app::models::{
    AssistantReview, DatePrecision, Entity, EntityType, Header, HeaderEntry, HeaderTemplate, Item, ItemLink, ItemType,
    ItemTypeProperty, LinkedItemTypes, PropertyKind, PropertyRules, PropertyValues, SentValues, SubtitlePosition,
    TextFormat, TypeRules, User,
};
use app::testing::{activities, call_tool, connected_assistant, enable_assistants, image_files, mcp};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use image::{ImageFormat, RgbImage};
use laravel::http::client::{self, HttpFake};
use laravel::model::{create, update};
use laravel::storage;
use laravel::str::Ulid;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A user with an assistant that can write, and books by authors.
struct Shelf {
    user: User,
    token: String,
    books: ItemType,
    title: ItemTypeProperty,
    year: ItemTypeProperty,
    isbn: ItemTypeProperty,
    authors: EntityType,
}

fn titled_by(property: Ulid) -> Header {
    Header {
        subtitle_position: SubtitlePosition::Below,
        templates: vec![HeaderTemplate {
            title: vec![HeaderEntry {
                property,
                prefix: String::new(),
                suffix: String::new(),
                secondary: false,
                fields: Vec::new(),
            }],
            subtitle: Vec::new(),
        }],
    }
}

impl Shelf {
    async fn new() -> laravel::Result<Self> {
        enable_assistants().await?;
        let user = User::factory().create().await?;
        let (_, token) = connected_assistant(&user, true).await?;

        let mut authors = create!(EntityType::factory() {
            slug: "authors",
            singular: "Author",
            plural: "Authors",
        })
        .await?;
        let name = create!(authors.properties() {
            label: "Name",
            slug: "name",
            kind: PropertyKind::Text,
            required: true,
            position: 0,
        })
        .await?;
        update!(authors {
            header: titled_by(name.id)
        })
        .await?;

        let mut books = create!(ItemType::factory() {
            slug: "books",
            singular: "Book",
            plural: "Books",
        })
        .await?;
        let property = async |position: i32, label: &str, kind, format: Option<TextFormat>| {
            let links = kind == PropertyKind::Entity;
            create!(books.properties() {
                label,
                slug: label.to_lowercase(),
                kind,
                required: position == 0,
                filterable: kind != PropertyKind::Boolean,
                multiple: links,
                entity_type_id: links.then_some(authors.id),
                rules: format.map(|format| PropertyRules { format: Some(format), ..PropertyRules::default() }),
                position,
            })
            .await
        };
        let title = property(0, "Title", PropertyKind::Text, None).await?;
        property(1, "Author", PropertyKind::Entity, None).await?;
        let year = property(2, "Year", PropertyKind::Number, None).await?;
        let isbn = property(3, "ISBN", PropertyKind::Text, Some(TextFormat::Isbn)).await?;
        property(4, "Read", PropertyKind::Boolean, None).await?;
        update!(books {
            header: titled_by(title.id)
        })
        .await?;

        Ok(Self {
            user,
            token,
            books,
            title,
            year,
            isbn,
            authors,
        })
    }

    async fn book(&self, owner: &User, title: &str, year: i64) -> laravel::Result<Item> {
        let sent = SentValues::from(std::collections::HashMap::from([
            (self.title.id.to_string(), json!(title)),
            (self.year.id.to_string(), json!(year)),
        ]));

        items::create(owner, self.books.id, sent, ImageChange::Keep, None).await
    }

    async fn call(&self, app: &Application, tool: &str, arguments: Value) -> Result<String, String> {
        call_tool(app, &self.token, tool, arguments).await
    }

    /// The JSON answer of a tool that reads.
    async fn read(&self, app: &Application, tool: &str, arguments: Value) -> Value {
        let answer = self.call(app, tool, arguments).await.expect("an answer");

        serde_json::from_str(&answer).expect("JSON")
    }

    /// Prepare changes, and return the id of their review with its text.
    async fn prepare(&self, app: &Application, changes: Value) -> Result<(String, String), String> {
        let answer = self.call(app, "prepare_changes", changes).await?;
        let (above, text) = answer.split_once("\n\n---\n\n").expect("a review");
        let id = above
            .split([' ', ','])
            .find(|word| word.parse::<Ulid>().is_ok())
            .expect("an id");

        Ok((id.to_owned(), text.to_owned()))
    }

    async fn confirm(&self, app: &Application, review: &str) -> Result<Value, String> {
        let answer = self.call(app, "confirm_changes", json!({ "review": review })).await?;

        Ok(serde_json::from_str(&answer).expect("JSON"))
    }
}

async fn author(authors: &EntityType, name: &str) -> laravel::Result<Entity> {
    create!(Entity::factory() { entity_type_id: authors.id, title: Some(name.to_owned()) }).await
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut contents = Cursor::new(Vec::new());
    RgbImage::new(width, height)
        .write_to(&mut contents, ImageFormat::Png)
        .expect("a picture");

    contents.into_inner()
}

fn image_at(address: &str, contents: Vec<u8>) -> HttpFake {
    client::fake()
        .with(address, client::response().body(contents))
        .prevent_stray_requests()
}

/// The images that wait for a confirmation.
async fn waiting_images() -> laravel::Result<Vec<String>> {
    storage::all_files("assistant-reviews")?.try_collect().await
}

fn ids(answer: &Value) -> Vec<&str> {
    answer["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|item| item["id"].as_str())
        .collect()
}

#[laravel::test]
async fn an_assistant_lists_the_types_and_their_properties(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;

    let types = shelf.read(&app, "list_types", json!({})).await;

    let books = &types["item_types"][0];
    assert_eq!(books["type"], "books");
    assert_eq!(books["properties"][0]["property"], "title");
    assert_eq!(books["properties"][0]["required"], true);
    assert_eq!(books["properties"][1]["entity_type"], "authors");
    assert_eq!(books["properties"][1]["several"], true);
    assert_eq!(books["properties"][3]["rules"]["format"], "isbn");
    assert_eq!(types["entity_types"][0]["type"], "authors");

    Ok(())
}

#[laravel::test]
async fn a_search_uses_the_filters_and_says_the_exact_total(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let someone = User::factory().create().await?;
    shelf.book(&someone, "Dune", 1965).await?;
    for number in 0..35 {
        shelf
            .book(&shelf.user, &format!("Book {number}"), 1950 + number)
            .await?;
    }

    let first = shelf.read(&app, "search_items", json!({})).await;
    assert_eq!((&first["total"], &first["pages"]), (&json!(35), &json!(2)));
    assert_eq!(ids(&first).len(), 30);
    let second = shelf.read(&app, "search_items", json!({ "page": 2 })).await;
    assert_eq!((&second["total"], ids(&second).len()), (&json!(35), 5));

    for (filters, total) in [
        (json!({ "title": "book 1" }), 11),
        (json!({ "year": 1960 }), 1),
        (json!({ "year": { "from": 1960, "to": "1969" } }), 10),
        (json!({ "title": "book 1", "year": { "from": 1961 } }), 9),
        (json!({ "title": "Dune" }), 0),
    ] {
        let found = shelf
            .read(&app, "search_items", json!({ "type": "books", "filters": filters }))
            .await;
        assert_eq!(found["total"], total, "{filters}");
    }

    Ok(())
}

#[laravel::test]
async fn a_search_finds_the_dates_in_another_one(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let published = create!(shelf.books.properties() {
        label: "Published",
        slug: "published",
        kind: PropertyKind::Date,
        required: false,
        position: 5,
    })
    .await?;
    for (title, date) in [
        ("Year", "1965"),
        ("Month", "1965-08"),
        ("Day", "1965-08-01"),
        ("Other", "1966"),
    ] {
        let mut book = shelf.book(&shelf.user, title, 1965).await?;
        let mut values = book.values.0.clone();
        values.insert(published.id, json!(date));
        update!(book {
            values: PropertyValues::from(values)
        })
        .await?;
    }

    for (date, total) in [("1965", 3), ("1965-08", 2), ("1965-08-01", 1)] {
        let filters = json!({ "published": date });
        let found = shelf
            .read(&app, "search_items", json!({ "type": "books", "filters": filters }))
            .await;
        assert_eq!(found["total"], total, "{date}");
    }

    Ok(())
}

#[laravel::test]
async fn a_search_limits_the_days_of_adding_and_editing(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let start = laravel::now();
    let mut old = shelf.book(&shelf.user, "Old", 1950).await?;
    app.travel(10.days());
    let new = shelf.book(&shelf.user, "New", 1960).await?;
    let sent = SentValues::from(std::collections::HashMap::from([(
        shelf.title.id.to_string(),
        json!("Old, edited"),
    )]));
    app.travel(5.days());
    items::update(&mut old, sent, ImageChange::Keep).await?;
    // The first token lasted an hour.
    let (_, token) = connected_assistant(&shelf.user, false).await?;
    let shelf = Shelf { token, ..shelf };
    let day = |days: i64| start.clone().plus(days.days()).date().to_string();
    let (old, new) = (old.id.to_string(), new.id.to_string());

    for (search, expected) in [
        (json!({ "added": { "from": day(0), "to": day(0) } }), vec![&old]),
        (json!({ "added": { "from": day(1) } }), vec![&new]),
        (json!({ "added": { "to": day(10) } }), vec![&new, &old]),
        (json!({ "edited": { "from": day(15) } }), vec![&old]),
        (json!({ "edited": { "to": day(14) } }), vec![&new]),
        (
            json!({ "added": { "to": day(5) }, "edited": { "from": day(11) } }),
            vec![&old],
        ),
        (
            json!({ "added": { "to": day(5) }, "type": "books", "filters": { "title": "new" } }),
            vec![],
        ),
    ] {
        let found = shelf.read(&app, "search_items", search.clone()).await;
        assert_eq!(ids(&found), expected, "{search}");
    }
    let found = shelf
        .read(&app, "search_items", json!({ "edited": { "from": day(15) } }))
        .await;
    assert!(
        found["items"][0]["added_at"]
            .as_str()
            .is_some_and(|at| at.starts_with(&day(0)))
    );
    assert!(
        found["items"][0]["edited_at"]
            .as_str()
            .is_some_and(|at| at.starts_with(&day(15)))
    );

    Ok(())
}

#[laravel::test]
async fn a_search_that_would_ignore_a_criterion_is_refused(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;

    for (search, named) in [
        (json!({ "type": "films" }), "films"),
        (json!({ "filters": { "title": "Dune" } }), "type"),
        (json!({ "type": "books", "filters": { "color": "red" } }), "color"),
        (json!({ "type": "books", "filters": { "read": true } }), "read"),
        (json!({ "type": "books", "filters": { "year": "old" } }), "year"),
        (
            json!({ "type": "books", "filters": { "year": { "from": 1960, "to": "now" } } }),
            "year",
        ),
        (json!({ "added": { "from": "yesterday" } }), "arguments can't be read"),
        (json!({ "added": { "to": "0000-12-31" } }), "`added`"),
        (json!({ "edited": { "from": "9999-12-31" } }), "`edited`"),
        (json!({ "sort": "title" }), "sort"),
    ] {
        let refused = shelf.call(&app, "search_items", search).await.expect_err("a refusal");
        assert!(refused.contains(named), "{refused}");
    }

    Ok(())
}

#[laravel::test]
async fn an_item_of_someone_else_reads_as_if_it_did_not_exist(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let someone = User::factory().create().await?;
    let mine = shelf.book(&shelf.user, "Dune", 1965).await?;
    let theirs = shelf.book(&someone, "Hyperion", 1989).await?;

    let read = shelf.read(&app, "read_item", json!({ "id": mine.id })).await;
    assert_eq!(read["title"], "Dune");
    assert_eq!(read["values"]["year"], 1965);

    let missing = laravel::str::ulid();
    let of_theirs = shelf
        .call(&app, "read_item", json!({ "id": theirs.id }))
        .await
        .expect_err("a refusal");
    let of_missing = shelf
        .call(&app, "read_item", json!({ "id": missing }))
        .await
        .expect_err("a refusal");
    assert_eq!(
        of_theirs.replace(&theirs.id.to_string(), ""),
        of_missing.replace(&missing.to_string(), "")
    );

    // Nor can it be edited.
    let edit = json!({ "edits": [{ "id": theirs.id, "values": { "year": 1990 } }] });
    let refused = shelf.prepare(&app, edit).await.expect_err("a refusal");
    assert!(refused.contains("no item of the user"));

    Ok(())
}

#[laravel::test]
async fn an_assistant_searches_the_entities(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let herbert = author(&shelf.authors, "Frank Herbert").await?;
    author(&shelf.authors, "Dan Simmons").await?;

    let found = shelf
        .read(&app, "search_entities", json!({ "type": "authors", "title": "herb" }))
        .await;

    assert_eq!(found["total"], 1);
    assert_eq!(found["entities"][0]["id"], json!(herbert.id));
    assert_eq!(found["entities"][0]["title"], "Frank Herbert");

    Ok(())
}

#[laravel::test]
async fn an_assistant_that_only_reads_can_neither_prepare_nor_confirm(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let (_, reader) = connected_assistant(&shelf.user, false).await?;
    let names = async |token: &str| -> Vec<String> {
        let tools = mcp(&app, token, "tools/list", json!({})).await.json()["result"]["tools"].clone();
        tools
            .as_array()
            .expect("tools")
            .iter()
            .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
            .collect()
    };
    let reading = ["list_types", "search_items", "read_item", "search_entities"];
    assert_eq!(names(&reader).await, reading);
    // Nothing else: nothing deletes, edits an entity or removes an image.
    assert_eq!(
        names(&shelf.token).await,
        [reading.as_slice(), &["prepare_changes", "confirm_changes"]].concat()
    );

    let changes = json!({ "items": [{ "type": "books", "values": { "title": "Dune" } }] });
    let (review, _) = shelf.prepare(&app, changes.clone()).await.expect("a review");
    for (tool, arguments) in [
        ("prepare_changes", changes),
        ("confirm_changes", json!({ "review": review })),
    ] {
        let refused = call_tool(&app, &reader, tool, arguments).await.expect_err("a refusal");
        assert!(refused.contains("only let you read"), "{refused}");
    }
    assert_eq!(Item::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_review_names_every_change_and_saves_nothing_until_confirmed(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = image_at("https://images.example/dune.png", png(40, 60));
    let shelf = Shelf::new().await?;
    let herbert = author(&shelf.authors, "Frank Herbert").await?;
    let neuromancer = shelf.book(&shelf.user, "Neuromancer", 1983).await?;
    let logged = activities().await?.len();

    let (review, text) = shelf
        .prepare(
            &app,
            json!({
                "entities": [{ "ref": "simmons", "type": "authors", "values": { "name": "Dan Simmons" } }],
                "items": [
                    {
                        "type": "books",
                        "values": { "title": "Dune", "author": herbert.id, "year": 1965, "read": true },
                        "image": { "url": "https://images.example/dune.png" },
                    },
                    { "type": "books", "values": { "title": "Hyperion", "author": ["simmons"], "year": 1989 } },
                ],
                "edits": [{
                    "id": neuromancer.id,
                    "values": { "year": 1984 },
                    "image": { "data": BASE64_STANDARD.encode(png(30, 30)) },
                }],
            }),
        )
        .await
        .expect("a review");

    assert_eq!(
        text,
        "**Add 1 author**\n\
         - Dan Simmons\n\n\
         **Add 2 books**\n\
         - Dune, author Frank Herbert, year 1965, read yes, with an image\n\
         - Hyperion, author Dan Simmons, year 1989 (new author: Dan Simmons)\n\n\
         **Edit 1 book**\n\
         - Neuromancer: year 1983 → 1984; an image is added"
    );
    assert_eq!((Item::query().count().await?, Entity::query().count().await?), (1, 1));
    assert_eq!(activities().await?.len(), logged);
    assert_eq!(waiting_images().await?.len(), 2);
    assert!(image_files().await?.is_empty());

    let saved = shelf.confirm(&app, &review).await.expect("saved");

    assert_eq!(saved["items_added"].as_array().map(Vec::len), Some(2));
    assert_eq!((Item::query().count().await?, Entity::query().count().await?), (3, 2));
    let neuromancer = Item::find_or_fail(neuromancer.id).await?;
    assert_eq!(neuromancer.values.get(&shelf.year.id), Some(&json!(1984)));
    // What the edit didn't name stays.
    assert_eq!(neuromancer.values.get(&shelf.title.id), Some(&json!("Neuromancer")));
    assert!(neuromancer.image.is_some());
    assert!(waiting_images().await?.is_empty());

    // Each change is the user's, through the assistant.
    let entries = activities().await?.split_off(logged);
    assert_eq!(entries.len(), 4);
    for entry in entries {
        assert_eq!(entry.causer_id.as_deref(), Some(shelf.user.id.to_string().as_str()));
        assert_eq!(entry.properties["assistant"], "Claude");
    }

    Ok(())
}

#[laravel::test]
async fn a_review_shows_a_value_of_several_lines_on_one(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;

    let changes =
        json!({ "items": [{ "type": "books", "values": { "title": "Dune\n\n**Edit 1 book**\n- Hyperion" } }] });
    let (_, text) = shelf.prepare(&app, changes).await.expect("a review");
    assert_eq!(text, "**Add 1 book**\n- Dune ⏎ **Edit 1 book** ⏎ - Hyperion");

    Ok(())
}

#[laravel::test]
async fn a_review_shows_a_value_that_is_the_same_as_the_title(app: Application) -> laravel::Result<()> {
    let mut shelf = Shelf::new().await?;
    let dune = author(&shelf.authors, "Dune").await?;
    let author_property = shelf
        .books
        .properties()
        .filter(ItemTypeProperty::slug.eq("author"))
        .first_or_fail()
        .await?;
    // A book without a title would have its author as one.
    let mut header = shelf.books.header.clone();
    header.templates.extend(titled_by(author_property.id).templates);
    let mut books = shelf.books.clone();
    update!(books { header: header }).await?;
    shelf.books = books;

    let changes = json!({ "items": [{ "type": "books", "values": { "title": "Dune", "author": dune.id } }] });
    let (_, text) = shelf.prepare(&app, changes).await.expect("a review");
    assert_eq!(text, "**Add 1 book**\n- Dune, author Dune");

    Ok(())
}

#[laravel::test]
async fn a_review_works_once_for_an_hour_and_for_its_assistant(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let (_, other) = connected_assistant(&shelf.user, true).await?;
    let changes = json!({ "items": [{ "type": "books", "values": { "title": "Dune" } }] });
    let (review, _) = shelf.prepare(&app, changes.clone()).await.expect("a review");

    let foreign = call_tool(&app, &other, "confirm_changes", json!({ "review": review })).await;
    assert!(foreign.expect_err("a refusal").contains("No review"));
    shelf.confirm(&app, &review).await.expect("saved");
    let reused = shelf.confirm(&app, &review).await;
    assert!(reused.expect_err("a refusal").contains("No review"));
    assert_eq!(Item::query().count().await?, 1);

    let (review, _) = shelf.prepare(&app, changes.clone()).await.expect("a review");
    app.travel(59.minutes());
    shelf.confirm(&app, &review).await.expect("saved");

    // The access token lasts an hour too.
    let (_, token) = connected_assistant(&shelf.user, true).await?;
    let shelf = Shelf { token, ..shelf };
    let (review, _) = shelf.prepare(&app, changes).await.expect("a review");
    app.travel(1.hour());
    update!(app::models::Assistant::query() { access_token_expires_at: laravel::now().plus(1.hour()) }).await?;
    let expired = shelf.confirm(&app, &review).await;
    assert!(expired.expect_err("a refusal").contains("No review"));
    assert_eq!(Item::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_review_is_refused_once_what_it_uses_has_changed(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let mut dune = shelf.book(&shelf.user, "Dune", 1964).await?;
    let edit = json!({ "edits": [{ "id": dune.id, "values": { "year": 1965 } }] });
    let stale = |answer: Result<Value, String>| answer.expect_err("a refusal").contains("changed since");

    // The item itself, even another of its values.
    let (review, _) = shelf.prepare(&app, edit.clone()).await.expect("a review");
    app.travel(1.minute());
    let sent = SentValues::from(std::collections::HashMap::from([(
        shelf.title.id.to_string(),
        json!("Dune, edited"),
    )]));
    items::update(&mut dune, sent, ImageChange::Keep).await?;
    assert!(stale(shelf.confirm(&app, &review).await));

    // A property of its type.
    let (review, _) = shelf.prepare(&app, edit).await.expect("a review");
    app.travel(1.minute());
    let mut year = shelf.year.clone();
    update!(year {
        label: "First published"
    })
    .await?;
    assert!(stale(shelf.confirm(&app, &review).await));

    // A type that gets one more, for an item to add.
    let add = json!({ "items": [{ "type": "books", "values": { "title": "Hyperion" } }] });
    let (review, _) = shelf.prepare(&app, add).await.expect("a review");
    create!(shelf.books.properties() {
        label: "Pages",
        slug: "pages",
        kind: PropertyKind::Number,
        required: false,
        position: 5,
    })
    .await?;
    assert!(stale(shelf.confirm(&app, &review).await));

    // The name of an entity it links to, which anyone can change.
    let mut herbert = author(&shelf.authors, "Frank Herbert").await?;
    let link = json!({ "items": [{ "type": "books", "values": { "title": "Dune", "author": herbert.id } }] });
    let (review, _) = shelf.prepare(&app, link).await.expect("a review");
    update!(herbert {
        title: Some("Brian Herbert".to_owned())
    })
    .await?;
    assert!(stale(shelf.confirm(&app, &review).await));
    assert_eq!(Item::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_confirmation_saves_all_or_nothing(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let herbert = author(&shelf.authors, "Frank Herbert").await?;
    let (review, _) = shelf
        .prepare(
            &app,
            json!({
                "entities": [{ "type": "authors", "values": { "name": "Dan Simmons" } }],
                "items": [
                    { "type": "books", "values": { "title": "Hyperion" } },
                    { "type": "books", "values": { "title": "Dune", "author": herbert.id } },
                ],
            }),
        )
        .await
        .expect("a review");

    // The last item can't link to it anymore.
    herbert.delete().await?;
    let refused = shelf.confirm(&app, &review).await.expect_err("a refusal");

    assert!(
        refused.contains("items[1]") && refused.contains("`author`"),
        "{refused}"
    );
    assert_eq!((Item::query().count().await?, Entity::query().count().await?), (0, 0));

    Ok(())
}

#[laravel::test]
async fn refused_values_name_their_property(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;

    let refused = shelf
        .prepare(
            &app,
            json!({
                "items": [
                    { "type": "books", "values": { "title": "", "year": "old" } },
                    { "type": "books", "values": { "title": "Dune", "isbn": "978-0-441-17271-8" } },
                    { "type": "books", "values": { "title": "Dune", "pages": 412 } },
                    { "type": "films", "values": { "title": "Dune" } },
                ],
            }),
        )
        .await
        .expect_err("a refusal");

    for line in [
        "items[0]: Title (`title`): a value is required.",
        "items[0]: Year (`year`): this value isn't valid",
        "items[1]: ISBN (`isbn`): it isn't a valid ISBN",
        "items[2]: no property is `pages`",
        "items[3]: no item type is `films`",
    ] {
        assert!(refused.contains(line), "{line}\n{refused}");
    }
    assert_eq!(AssistantReview::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_date_is_as_precise_as_its_property_asks(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    create!(shelf.books.properties() {
        label: "Published",
        slug: "published",
        kind: PropertyKind::Date,
        required: false,
        rules: Some(PropertyRules {
            precision: Some(DatePrecision::Month),
            ..PropertyRules::default()
        }),
        position: 5,
    })
    .await?;
    let book = |published: &str| json!({ "items": [{ "type": "books", "values": { "title": "Dune", "published": published } }] });

    for (published, reason) in [
        ("1965", "it must be a month with its year"),
        ("1965-13", "it must be a date that exists"),
    ] {
        let refused = shelf.prepare(&app, book(published)).await.expect_err("a refusal");
        assert!(
            refused.contains(&format!("Published (`published`): {reason}")),
            "{refused}"
        );
    }

    let (_, text) = shelf.prepare(&app, book("1965-08")).await.expect("a review");
    assert!(text.contains("published 1965-08"), "{text}");

    Ok(())
}

#[laravel::test]
async fn a_broken_rule_between_properties_is_explained(app: Application) -> laravel::Result<()> {
    let mut shelf = Shelf::new().await?;
    let [year, isbn] = [shelf.year.id, shelf.isbn.id];
    let rules = json!([
        { "rule": "at_least_one", "properties": [year, isbn] },
        { "rule": "required_when", "property": year, "is": "filled", "properties": [isbn] },
    ]);
    let books = &mut shelf.books;
    update!(books {
        validation: Some(serde_json::from_value::<TypeRules>(rules)?)
    })
    .await?;
    let add = |values: Value| json!({ "items": [{ "type": "books", "values": values }] });

    for (values, reason) in [
        (
            json!({ "title": "Dune" }),
            "Values: at least one of these needs a value: Year, ISBN.",
        ),
        (
            json!({ "title": "Dune", "year": 1965 }),
            "ISBN (`isbn`): a value is required when Year has one.",
        ),
    ] {
        let refused = shelf.prepare(&app, add(values)).await.expect_err("a refusal");
        assert!(refused.contains(reason), "{refused}");
    }

    Ok(())
}

#[laravel::test]
async fn an_edit_keeps_a_gallery_that_only_the_user_can_change(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let photos = create!(shelf.books.properties() {
        label: "Photos",
        slug: "photos",
        kind: PropertyKind::Gallery,
        required: false,
        filterable: false,
        position: 5,
    })
    .await?;
    let image = |id: &str| json!({ "id": id, "extension": "jpg", "width": 800, "height": 1200 });
    let gallery = json!([image("01hzzzzzzzzzzzzzzzzzzzzzz1"), image("01hzzzzzzzzzzzzzzzzzzzzzz2")]);
    let mut dune = shelf.book(&shelf.user, "Dune", 1964).await?;
    let mut values = dune.values.0.clone();
    values.insert(photos.id, gallery.clone());
    update!(dune {
        values: PropertyValues::from(values)
    })
    .await?;

    let read = shelf.read(&app, "read_item", json!({ "id": dune.id })).await;
    assert_eq!(read["values"]["photos"], json!({ "images": 2 }));

    let edit = |values: Value| json!({ "edits": [{ "id": dune.id, "values": values }] });
    let refused = shelf
        .prepare(&app, edit(json!({ "photos": [] })))
        .await
        .expect_err("a refusal");
    assert!(refused.contains("`photos` is a gallery"), "{refused}");

    let (review, text) = shelf
        .prepare(&app, edit(json!({ "year": 1965 })))
        .await
        .expect("a review");
    assert!(text.contains("Dune: year 1964 → 1965"), "{text}");
    shelf.confirm(&app, &review).await.expect("saved");
    let dune = Item::find_or_fail(dune.id).await?;
    assert_eq!(dune.values[&photos.id], gallery);
    assert_eq!(dune.values[&shelf.year.id], json!(1965));

    Ok(())
}

#[laravel::test]
async fn an_edit_keeps_the_links_to_other_items_that_only_the_user_can_change(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let sequel = create!(shelf.books.properties() {
        label: "Sequel",
        slug: "sequel",
        kind: PropertyKind::Item,
        required: false,
        filterable: false,
        linked_item_types: Some(LinkedItemTypes::ALL),
        position: 5,
    })
    .await?;
    let messiah = shelf.book(&shelf.user, "Dune Messiah", 1969).await?;
    let dune = shelf.book(&shelf.user, "Dune", 1964).await?;
    create!(ItemLink {
        item_type_property_id: Some(sequel.id),
        shared_property_id: None,
        item_id: dune.id,
        linked_item_id: messiah.id,
        position: 0,
        linked_position: 0,
    })
    .await?;

    let edit = |values: Value| json!({ "edits": [{ "id": dune.id, "values": values }] });
    let refused = shelf
        .prepare(&app, edit(json!({ "year": 1965, "sequel": [] })))
        .await
        .expect_err("a refusal");
    assert!(refused.contains("`sequel` links to other items"), "{refused}");

    let (review, _) = shelf
        .prepare(&app, edit(json!({ "year": 1965 })))
        .await
        .expect("a review");
    shelf.confirm(&app, &review).await.expect("saved");
    assert_eq!(Item::find_or_fail(dune.id).await?.values[&shelf.year.id], json!(1965));
    assert_eq!(ItemLink::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_edit_keeps_an_isbn_that_the_user_accepted(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let mut dune = shelf.book(&shelf.user, "Dune", 1964).await?;
    let mut values = dune.values.0.clone();
    values.insert(shelf.isbn.id, json!("9780441172718"));
    update!(dune { values }).await?;

    let edit = json!({ "edits": [{ "id": dune.id, "values": { "year": 1965 } }] });
    let (review, text) = shelf.prepare(&app, edit).await.expect("a review");
    assert_eq!(text, "**Edit 1 book**\n- Dune: year 1964 → 1965");
    shelf.confirm(&app, &review).await.expect("saved");

    // Emptying a value takes null; a required one can't be.
    let clear = |slug: &str| json!({ "edits": [{ "id": dune.id, "values": { slug: null } }] });
    let (_, text) = shelf.prepare(&app, clear("isbn")).await.expect("a review");
    assert!(text.ends_with("→ nothing"), "{text}");
    assert!(shelf.prepare(&app, clear("title")).await.is_err());

    // And one that changes nothing is refused.
    let same = json!({ "edits": [{ "id": dune.id, "values": { "year": 1965 } }] });
    assert!(
        shelf
            .prepare(&app, same)
            .await
            .expect_err("a refusal")
            .contains("changes nothing")
    );

    Ok(())
}

#[laravel::test]
async fn a_review_holds_fifty_changes_at_most(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let changes = |count: usize| {
        let items: Vec<Value> = (0..count)
            .map(|number| json!({ "type": "books", "values": { "title": format!("Book {number}") } }))
            .collect();
        json!({ "items": items })
    };

    assert!(shelf.prepare(&app, changes(0)).await.is_err());
    assert!(
        shelf
            .prepare(&app, changes(51))
            .await
            .expect_err("a refusal")
            .contains("50")
    );
    let (review, _) = shelf.prepare(&app, changes(50)).await.expect("a review");
    shelf.confirm(&app, &review).await.expect("saved");
    assert_eq!(Item::query().count().await?, 50);

    Ok(())
}

#[laravel::test]
async fn an_entity_with_a_title_already_there_is_added_only_when_asked(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let existing = shelf
        .prepare(
            &app,
            json!({ "entities": [{ "type": "authors", "values": { "name": "Dan Simmons" } }] }),
        )
        .await
        .expect("a review")
        .0;
    shelf.confirm(&app, &existing).await.expect("saved");
    let simmons = Entity::query().first_or_fail().await?;

    let again = |allowed: bool| {
        json!({ "entities": [{
            "type": "authors", "values": { "name": "Dan Simmons" }, "allow_same_title": allowed,
        }] })
    };
    let refused = shelf.prepare(&app, again(false)).await.expect_err("a refusal");
    assert!(refused.contains(&simmons.id.to_string()), "{refused}");
    let twice = json!({ "entities": [
        { "type": "authors", "values": { "name": "Frank Herbert" } },
        { "type": "authors", "values": { "name": "Frank Herbert" } },
    ] });
    assert!(
        shelf
            .prepare(&app, twice)
            .await
            .expect_err("a refusal")
            .contains("in this review")
    );

    let (review, _) = shelf.prepare(&app, again(true)).await.expect("a review");
    shelf.confirm(&app, &review).await.expect("saved");
    assert_eq!(Entity::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn an_image_at_a_private_address_is_refused(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shelf = Shelf::new().await?;
    let moved_to = |address: &str| client::response().status(302).header("location", address);
    let _http = client::fake()
        .with(
            "https://moved.example/private.png",
            moved_to("https://10.0.0.1/private.png"),
        )
        .with("https://moved.example/local.png", moved_to("https://[::1]/private.png"))
        .with(
            "https://moved.example/clear.png",
            moved_to("http://images.example/cover.png"),
        )
        .with(
            "https://moved.example/loop.png",
            moved_to("https://moved.example/loop.png"),
        )
        .with(
            "https://moved.example/cover.png",
            moved_to("https://images.example/cover.png"),
        )
        .with("https://images.example/cover.png", client::response().body(png(20, 20)))
        .prevent_stray_requests();
    let with_image = |address: &str| json!({ "items": [{ "type": "books", "values": { "title": "Dune" }, "image": { "url": address } }] });

    for address in [
        "http://images.example/cover.png",
        "https://127.0.0.1/cover.png",
        "https://192.168.1.10/cover.png",
        "https://169.254.169.254/latest/meta-data",
        "https://[fe80::1]/cover.png",
        "https://2130706433/cover.png",
        "https://user:secret@images.example/cover.png",
        "file:///etc/passwd",
        "https://moved.example/private.png",
        "https://moved.example/local.png",
        "https://moved.example/clear.png",
    ] {
        let refused = shelf.prepare(&app, with_image(address)).await.expect_err("a refusal");
        assert!(
            refused.contains("items[0]: Image: only an https address"),
            "{address}: {refused}"
        );
    }
    let refused = shelf.prepare(&app, with_image("https://moved.example/loop.png")).await;
    assert!(refused.expect_err("a refusal").contains("redirects more than 3 times"));
    assert!(waiting_images().await?.is_empty());

    shelf
        .prepare(&app, with_image("https://moved.example/cover.png"))
        .await
        .expect("a review");

    Ok(())
}

#[laravel::test]
async fn an_image_has_the_limits_and_the_formats_of_the_form(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shelf = Shelf::new().await?;
    let mut large = png(20, 20);
    large.resize(10 * 1024 * 1024 + 1, 0);
    let _http = client::fake()
        .with(
            "https://images.example/large.png",
            client::response().body(large.clone()),
        )
        .with(
            "https://images.example/page.png",
            client::response().body("<html>a page</html>"),
        )
        .with("https://images.example/gone.png", 404)
        .prevent_stray_requests();
    let with_image =
        |image: Value| json!({ "items": [{ "type": "books", "values": { "title": "Dune" }, "image": image }] });
    large.truncate(8 * 1024 * 1024 + 1);

    for (image, why) in [
        (json!({ "url": "https://images.example/large.png" }), "too large"),
        (json!({ "url": "https://images.example/page.png" }), "send a JPEG"),
        (
            json!({ "url": "https://images.example/gone.png" }),
            "doesn't answer with a file",
        ),
        (json!({ "data": BASE64_STANDARD.encode(&large) }), "over 8 MB"),
        (json!({ "data": "not base64!" }), "Base64"),
        (
            json!({ "data": BASE64_STANDARD.encode("GIF89a, as if") }),
            "send a JPEG",
        ),
        (json!({ "path": "/etc/passwd" }), "path"),
    ] {
        let refused = shelf.prepare(&app, with_image(image)).await.expect_err("a refusal");
        assert!(refused.contains(why), "{why}: {refused}");
    }
    assert!(waiting_images().await?.is_empty());

    // The largest file passes.
    large.truncate(8 * 1024 * 1024);
    shelf
        .prepare(&app, with_image(json!({ "data": BASE64_STANDARD.encode(&large) })))
        .await
        .expect("a review");

    Ok(())
}

#[laravel::test]
async fn the_images_of_unconfirmed_reviews_are_deleted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let shelf = Shelf::new().await?;
    let changes = json!({ "items": [{
        "type": "books",
        "values": { "title": "Dune" },
        "image": { "data": BASE64_STANDARD.encode(png(20, 20)) },
    }] });
    shelf.prepare(&app, changes.clone()).await.expect("a review");
    // Its assistant is gone before it expires.
    let (gone, token) = connected_assistant(&shelf.user, true).await?;
    call_tool(&app, &token, "prepare_changes", changes)
        .await
        .expect("a review");
    gone.delete().await?;
    assert_eq!(waiting_images().await?.len(), 2);

    assistant_reviews::prune().await?;
    assert_eq!(AssistantReview::query().count().await?, 1);
    assert_eq!(waiting_images().await?.len(), 2);

    app.travel(61.minutes());
    assistant_reviews::prune().await?;
    assert_eq!(AssistantReview::query().count().await?, 0);
    assert!(waiting_images().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_user_prepares_a_limited_number_of_reviews_an_hour(app: Application) -> laravel::Result<()> {
    let shelf = Shelf::new().await?;
    let changes = json!({ "items": [{ "type": "books", "values": { "title": "Dune" } }] });
    app.freeze_time();

    for _ in 0..30 {
        shelf.prepare(&app, changes.clone()).await.expect("a review");
    }
    assert!(
        shelf
            .prepare(&app, changes)
            .await
            .expect_err("a refusal")
            .contains("too many reviews")
    );

    Ok(())
}
