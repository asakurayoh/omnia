use std::collections::HashMap;

use laravel::db::seeder;
use laravel::model::create;
use serde_json::{Value, json};

use crate::actions::{activity_log, item_types, items};
use crate::models::{Author, Gender, ItemType, User};

/// The demo administrator's address.
pub const DEMO_EMAIL: &str = "demo@example.com";

/// Fill the database with the demo data, as the console. Model events stay on: the activity log records through them.
#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    activity_log::as_author(Author::Console, demo_data()).await?;

    Ok(())
}

/// The demo data, which installs the application: an administrator to sign in as, with two item types, books and
/// records, each with a card layout, and a few items of each in their collection. The dev toolbar's shortcut fills the
/// application with it too.
pub async fn demo_data() -> laravel::Result<User> {
    let demo = create!(User::factory().admin() {
        name: "Demo User",
        email: DEMO_EMAIL,
    })
    .await?;

    let books = item_type(
        ("Book", "Books", Gender::Masculine, "books"),
        json!([
            { "label": "Title", "slug": "title", "kind": "text", "required": true },
            { "label": "Author", "slug": "author", "kind": "text", "required": false },
            { "label": "Year", "slug": "year", "kind": "number", "required": false },
            { "label": "Publisher", "slug": "publisher", "kind": "text", "required": false },
            { "label": "Summary", "slug": "summary", "kind": "long_text", "required": false },
            { "label": "Read", "slug": "read", "kind": "boolean", "required": false },
        ]),
        json!([
            { "title": [entry("title")], "subtitle": [entry("author"), year()] },
            { "title": [entry("title")], "subtitle": [entry("author")] },
            { "title": [entry("title")], "subtitle": [] },
        ]),
        json!({ "left": ["publisher"], "right": ["read"], "wide": ["summary"] }),
    )
    .await?;
    let records = item_type(
        ("Record", "Records", Gender::Masculine, "records"),
        json!([
            { "label": "Title", "slug": "title", "kind": "text", "required": true },
            { "label": "Artist", "slug": "artist", "kind": "text", "required": false },
            { "label": "Year", "slug": "year", "kind": "number", "required": false },
            { "label": "Label", "slug": "label", "kind": "text", "required": false },
            { "label": "Speed", "slug": "speed", "kind": "number", "required": false },
        ]),
        json!([
            { "title": [entry("title")], "subtitle": [entry("artist"), year()] },
            { "title": [entry("title")], "subtitle": [entry("artist")] },
            { "title": [entry("title")], "subtitle": [] },
        ]),
        json!({ "left": ["label"], "right": ["speed"] }),
    )
    .await?;

    // Oldest first, so the collection shows the last one on top.
    item(
        &demo,
        &books,
        &[
            ("title", json!("Dune")),
            ("author", json!("Frank Herbert")),
            ("year", json!(1965)),
            ("publisher", json!("Chilton Books")),
            (
                "summary",
                json!(
                    "On the desert planet Arrakis, young Paul Atreides is drawn into a war over the spice.\n\nThe first novel of the Dune saga."
                ),
            ),
            ("read", json!(true)),
        ],
    )
    .await?;
    item(&demo, &books, &[("title", json!("Foundation")), ("year", json!(1951))]).await?;
    item(
        &demo,
        &records,
        &[
            ("title", json!("Kind of Blue")),
            ("artist", json!("Miles Davis")),
            ("year", json!(1959)),
            ("label", json!("Columbia")),
            ("speed", json!(33)),
        ],
    )
    .await?;

    Ok(demo)
}

/// A property of a header template, as the Header step sends it.
fn entry(slug: &str) -> Value {
    json!({ "property": slug, "prefix": "", "suffix": "" })
}

/// The year in brackets after what comes before it, like “Frank Herbert (1965)”.
fn year() -> Value {
    json!({ "property": "year", "prefix": "(", "suffix": ")" })
}

async fn item_type(
    (singular, plural, gender, slug): (&str, &str, Gender, &str),
    properties: Value,
    templates: Value,
    layout: Value,
) -> laravel::Result<ItemType> {
    let mut item_type = item_types::create(
        singular.to_owned(),
        plural.to_owned(),
        gender,
        slug.to_owned(),
        serde_json::from_value(properties)?,
        serde_json::from_value(json!({ "subtitle_position": "below", "templates": templates }))?,
        Some(serde_json::from_value(layout)?),
    )
    .await?;
    item_type.load(ItemType::properties).await?;

    Ok(item_type)
}

/// An item of `item_type` in the user's collection, with its values by property slug.
async fn item(user: &User, item_type: &ItemType, values: &[(&str, Value)]) -> laravel::Result<()> {
    let fields: HashMap<String, Value> = item_type
        .properties
        .iter()
        .filter_map(|property| {
            let (_, value) = values.iter().find(|(slug, _)| *slug == property.slug)?;
            Some((property.id.to_string(), value.clone()))
        })
        .collect();
    items::create(user, item_type.id, fields).await?;

    Ok(())
}
