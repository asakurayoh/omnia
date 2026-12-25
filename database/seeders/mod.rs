use std::collections::HashMap;
use std::io::Cursor;
use std::pin::Pin;

use image::ImageFormat;
use laravel::db::seeder;
use laravel::model::create;
use laravel::str::Ulid;
use serde_json::{Value, json};
use spatie_activitylog::without_logging;

use crate::actions::entity_types::Names;
use crate::actions::images::ImageChange;
use crate::actions::{entities, entity_types, galleries, item_types, items, shared_properties};
use crate::models::{EntityType, Gender, ItemType, PropertyFields, SentValues, SharedProperty, TypeProperty, User};

const PEPPER_CARROT: &[u8] = include_bytes!("images/pepper-carrot-3.jpg");
const DAVID_REVOY: &[u8] = include_bytes!("images/david-revoy.jpg");
const ADA_ZANGEMANN: &[u8] = include_bytes!("images/ada-zangemann.jpg");

/// The demo administrator's address.
pub const DEMO_EMAIL: &str = "demo@example.com";

/// Fill the database with the demo data.
#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    demo_data().await?;

    Ok(())
}

/// The demo data, which installs the application: an administrator to sign in as, with four entity types, authors,
/// countries, publishers and actors, and their entities, and three item types, books, records and films, each with a
/// card layout and a few items in their collection, some with an image, and two books with a gallery of photos. Authors
/// can have one too, and one does. All the entities but the actors have a page. Publishers link to their country, books
/// to their authors and to their publisher, and films to their actors, with the role of each. Books and films share a
/// two-way property, Sequel to and Prequel to, which links the first three books of Dune. The dev toolbar's
/// shortcut fills the application with it too. The activity log records none of it.
pub async fn demo_data() -> laravel::Result<User> {
    // On the heap, since a scope around this many steps overflows a thread's stack in a debug build, and without its own
    // type, which is too deep for the compiler to check.
    let filling: Pin<Box<dyn Future<Output = laravel::Result<User>> + Send>> = Box::pin(fill());

    without_logging(filling).await
}

async fn fill() -> laravel::Result<User> {
    let demo = create!(User::factory().admin() {
        name: "Demo User",
        email: DEMO_EMAIL,
    })
    .await?;

    let authors = entity_type(
        ("Author", "Authors", "authors"),
        json!([
            { "label": "Name", "slug": "name", "kind": "text", "required": true },
            { "label": "Nationality", "slug": "nationality", "kind": "text", "required": false },
            { "label": "Birth year", "slug": "birth-year", "kind": "number", "required": false },
            { "label": "Biography", "slug": "biography", "kind": "long_text", "required": false },
        ]),
        json!([
            { "title": [entry("name")], "subtitle": [entry("nationality")] },
            { "title": [entry("name")], "subtitle": [] },
        ]),
        json!({ "list": ["nationality", "birth-year", "biography"] }),
        true,
        true,
    )
    .await?;
    let countries = entity_type(
        ("Country", "Countries", "countries"),
        json!([
            { "label": "Name", "slug": "name", "kind": "text", "required": true },
            { "label": "Continent", "slug": "continent", "kind": "text", "required": false },
            { "label": "Capital", "slug": "capital", "kind": "text", "required": false },
        ]),
        json!([{ "title": [entry("name")], "subtitle": [entry("continent")] }, { "title": [entry("name")], "subtitle": [] }]),
        json!({ "list": ["continent", "capital"] }),
        false,
        true,
    )
    .await?;
    let mut country_entry = entry("country");
    country_entry["fields"] = name_and(&countries, "continent");
    // The whole subtitle has the same size.
    country_entry["fields"][1]["secondary"] = json!(false);
    let publishers = entity_type(
        ("Publisher", "Publishers", "publishers"),
        json!([
            { "label": "Name", "slug": "name", "kind": "text", "required": true },
            { "label": "City", "slug": "city", "kind": "text", "required": false },
            {
                "label": "Country", "slug": "country", "kind": "entity", "required": false,
                "entity_type_id": countries.id,
            },
        ]),
        json!([
            { "title": [entry("name")], "subtitle": [country_entry] },
            { "title": [entry("name")], "subtitle": [] },
        ]),
        json!({ "list": ["city"] }),
        false,
        true,
    )
    .await?;

    let actors = entity_type(
        ("Actor", "Actors", "actors"),
        json!([
            { "label": "Name", "slug": "name", "kind": "text", "required": true },
            { "label": "Nationality", "slug": "nationality", "kind": "text", "required": false },
        ]),
        json!([{ "title": [entry("name")], "subtitle": [] }]),
        json!({ "list": ["nationality"] }),
        false,
        false,
    )
    .await?;

    let frank_herbert = author(
        &authors,
        "Frank Herbert",
        Some("American"),
        Some(1920),
        "American science fiction writer, best known for Dune and its sequels.",
        None,
    )
    .await?;
    author(
        &authors,
        "Isaac Asimov",
        Some("American"),
        Some(1920),
        "American writer and biochemist, best known for the Foundation series.",
        None,
    )
    .await?;
    let terry_pratchett = author(
        &authors,
        "Terry Pratchett",
        Some("British"),
        Some(1948),
        "British humorist, best known for the Discworld novels.",
        None,
    )
    .await?;
    let neil_gaiman = author(
        &authors,
        "Neil Gaiman",
        Some("British"),
        Some(1960),
        "British author of novels and comic books, like American Gods and The Sandman.",
        None,
    )
    .await?;
    author(
        &authors,
        "Ursula K. Le Guin",
        Some("American"),
        Some(1929),
        "American author, best known for the Earthsea books.",
        None,
    )
    .await?;
    author(
        &authors,
        "Élisabeth Vonarburg",
        Some("Canadian"),
        Some(1947),
        "Quebec science fiction writer, best known for the Tyranaël series.",
        None,
    )
    .await?;
    let matthias_kirschner = author(
        &authors,
        "Matthias Kirschner",
        None,
        None,
        "President of the Free Software Foundation Europe, author of Ada & Zangemann.",
        None,
    )
    .await?;
    let sandra_brandstatter = author(
        &authors,
        "Sandra Brandstätter",
        Some("Austrian"),
        Some(1980),
        "Austrian illustrator and character designer, who drew Ada & Zangemann.",
        None,
    )
    .await?;
    let david_revoy = author(
        &authors,
        "David Revoy",
        Some("French"),
        Some(1981),
        "French illustrator, best known for the free webcomic Pepper&Carrot.",
        Some(DAVID_REVOY),
    )
    .await?;
    country(&countries, "Canada", "North America", "Ottawa").await?;
    let united_states = country(&countries, "United States", "North America", "Washington").await?;
    let united_kingdom = country(&countries, "United Kingdom", "Europe", "London").await?;
    let france = country(&countries, "France", "Europe", "Paris").await?;
    let chilton_books = publisher(&publishers, "Chilton Books", "Philadelphia", united_states).await?;
    publisher(&publishers, "Gnome Press", "New York", united_states).await?;
    let gollancz = publisher(&publishers, "Gollancz", "London", united_kingdom).await?;
    let cf_editions = publisher(&publishers, "C&F éditions", "Caen", france).await?;

    let timothee_chalamet = actor(&actors, "Timothée Chalamet", "American").await?;
    let rebecca_ferguson = actor(&actors, "Rebecca Ferguson", "Swedish").await?;
    let zendaya = actor(&actors, "Zendaya", "American").await?;
    let keanu_reeves = actor(&actors, "Keanu Reeves", "Canadian").await?;
    let laurence_fishburne = actor(&actors, "Laurence Fishburne", "American").await?;
    let carrie_anne_moss = actor(&actors, "Carrie-Anne Moss", "Canadian").await?;

    let mut author = entry("author");
    author["fields"] = name_and(&authors, "nationality");
    let books_layout = json!({
        "left": ["publisher", "isbn", "website"], "right": ["read"], "wide": ["summary", "photos"],
        "fields": { "publisher": name_and(&publishers, "city") },
    });
    let mut books = item_type(
        ("Book", "Books", Gender::Masculine, "books"),
        json!([
            { "label": "Title", "slug": "title", "kind": "text", "required": true },
            {
                "label": "Author", "slug": "author", "kind": "entity", "required": false,
                "entity_type_id": authors.id, "multiple": true,
            },
            { "label": "Year", "slug": "year", "kind": "number", "required": false, "sortable": true },
            { "label": "Photos", "slug": "photos", "kind": "gallery", "required": false },
            {
                "label": "Publisher", "slug": "publisher", "kind": "entity", "required": false,
                "entity_type_id": publishers.id, "sortable": true,
            },
            { "label": "Summary", "slug": "summary", "kind": "long_text", "required": false },
            { "label": "Read", "slug": "read", "kind": "boolean", "required": false },
            { "label": "Website", "slug": "website", "kind": "url", "required": false },
            { "label": "ISBN", "slug": "isbn", "kind": "text", "required": false, "rules": { "format": "isbn" } },
        ]),
        json!([
            { "title": [entry("title")], "subtitle": [author.clone(), year()] },
            { "title": [entry("title")], "subtitle": [author] },
            { "title": [entry("title")], "subtitle": [] },
        ]),
        books_layout.clone(),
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
    let films_layout = json!({ "left": [], "right": [], "wide": ["actors"] });
    let mut films = item_type(
        ("Film", "Films", Gender::Masculine, "films"),
        json!([
            { "label": "Title", "slug": "title", "kind": "text", "required": true },
            { "label": "Year", "slug": "year", "kind": "number", "required": false },
            {
                "label": "Actors", "slug": "actors", "kind": "entity", "required": false,
                "entity_type_id": actors.id, "multiple": true,
                "link_value": { "label": "Role", "kind": "text", "required": false },
            },
        ]),
        json!([
            { "title": [entry("title"), secondary(year())], "subtitle": [] },
            { "title": [entry("title")], "subtitle": [] },
        ]),
        films_layout.clone(),
    )
    .await?;
    // It names both types, which have to exist first.
    let sequel = Box::pin(shared_properties::create(serde_json::from_value(json!({
        "label": "Sequel to", "slug": "sequel-to", "kind": "item", "linked_item_types": [books.id, films.id],
        "two_way": true, "other_label": "Prequel to",
    }))?))
    .await?;
    share_with(&mut books, &sequel, books_layout).await?;
    share_with(&mut films, &sequel, films_layout).await?;

    // Oldest first, so the collection shows the last one on top.
    let dune = item(
        &demo,
        &books,
        &[
            ("title", json!("Dune")),
            ("author", json!([frank_herbert])),
            ("year", json!(1965)),
            ("publisher", json!([chilton_books])),
            (
                "summary",
                json!(
                    "On the desert planet Arrakis, young Paul Atreides is drawn into a war over the spice.\n\nThe first novel of the Dune saga."
                ),
            ),
            ("read", json!(true)),
            ("isbn", json!("9780441013593")),
        ],
        None,
    )
    .await?;
    let dune_messiah = item(
        &demo,
        &books,
        &[
            ("title", json!("Dune Messiah")),
            ("author", json!([frank_herbert])),
            ("year", json!(1969)),
            ("sequel-to", json!([dune])),
        ],
        None,
    )
    .await?;
    item(
        &demo,
        &books,
        &[
            ("title", json!("Children of Dune")),
            ("author", json!([frank_herbert])),
            ("year", json!(1976)),
            ("sequel-to", json!([dune_messiah])),
        ],
        None,
    )
    .await?;
    item(
        &demo,
        &books,
        &[
            ("title", json!("Foundation")),
            ("year", json!(1951)),
            ("isbn", json!("0553293354")),
        ],
        None,
    )
    .await?;
    item(
        &demo,
        &books,
        &[
            ("title", json!("Good Omens")),
            ("author", json!([terry_pratchett, neil_gaiman])),
            ("year", json!(1990)),
            ("publisher", json!([gollancz])),
            ("isbn", json!("9780575048003")),
        ],
        None,
    )
    .await?;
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
        None,
    )
    .await?;
    item(
        &demo,
        &films,
        &[
            ("title", json!("The Matrix")),
            ("year", json!(1999)),
            (
                "actors",
                json!([
                    { "entity": keanu_reeves, "value": "Neo" },
                    { "entity": laurence_fishburne, "value": "Morpheus" },
                    { "entity": carrie_anne_moss, "value": "Trinity" },
                    { "entity": keanu_reeves, "value": "Thomas Anderson" },
                ]),
            ),
        ],
        None,
    )
    .await?;
    item(
        &demo,
        &films,
        &[
            ("title", json!("Dune")),
            ("year", json!(2021)),
            (
                "actors",
                json!([
                    { "entity": timothee_chalamet, "value": "Paul Atreides" },
                    { "entity": rebecca_ferguson, "value": "Lady Jessica" },
                    { "entity": zendaya, "value": "Chani" },
                ]),
            ),
        ],
        None,
    )
    .await?;
    // Covers under a free license, like David Revoy's portrait: see `images/LICENSES.md`. The photos are parts of them.
    let sending = photos(
        &demo,
        &[
            (ADA_ZANGEMANN, [525, 290, 240, 440]),
            (ADA_ZANGEMANN, [250, 615, 200, 155]),
            (ADA_ZANGEMANN, [190, 340, 340, 250]),
            (ADA_ZANGEMANN, [215, 30, 140, 105]),
            (ADA_ZANGEMANN, [300, 130, 160, 180]),
            (ADA_ZANGEMANN, [425, 20, 150, 105]),
            (ADA_ZANGEMANN, [445, 570, 250, 180]),
            (ADA_ZANGEMANN, [685, 500, 90, 110]),
            (ADA_ZANGEMANN, [105, 270, 90, 220]),
            (ADA_ZANGEMANN, [80, 90, 270, 220]),
        ],
    );
    let ada_photos = Box::pin(sending).await?;
    let sending = photos(
        &demo,
        &[
            (PEPPER_CARROT, [195, 345, 190, 260]),
            (DAVID_REVOY, [60, 100, 380, 300]),
            (PEPPER_CARROT, [370, 340, 190, 200]),
            (PEPPER_CARROT, [70, 590, 160, 200]),
            (DAVID_REVOY, [200, 590, 230, 205]),
            (DAVID_REVOY, [0, 0, 200, 280]),
            (PEPPER_CARROT, [230, 440, 230, 200]),
            (PEPPER_CARROT, [60, 250, 200, 250]),
            (DAVID_REVOY, [20, 500, 300, 210]),
            (DAVID_REVOY, [400, 470, 200, 160]),
        ],
    );
    let pepper_photos = Box::pin(sending).await?;
    item(
        &demo,
        &books,
        &[
            ("title", json!("Ada & Zangemann")),
            ("author", json!([matthias_kirschner, sandra_brandstatter])),
            ("year", json!(2023)),
            ("publisher", json!([cf_editions])),
            ("photos", ada_photos),
            (
                "website",
                json!({ "url": "https://fsfe.org/activities/ada-zangemann/", "text": "The book’s page" }),
            ),
        ],
        Some(ADA_ZANGEMANN),
    )
    .await?;
    item(
        &demo,
        &books,
        &[
            ("title", json!("Pepper&Carrot, Book 3")),
            ("author", json!([david_revoy])),
            ("year", json!(2018)),
            ("photos", pepper_photos),
            ("website", json!({ "url": "https://www.peppercarrot.com" })),
        ],
        Some(PEPPER_CARROT),
    )
    .await?;
    item(
        &demo,
        &records,
        &[
            ("title", json!("Open Goldberg Variations")),
            ("artist", json!("Kimiko Ishizaka")),
            ("year", json!(2012)),
        ],
        Some(include_bytes!("images/open-goldberg-variations.jpg")),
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

/// The same property, smaller and paler than the rest.
fn secondary(mut entry: Value) -> Value {
    entry["secondary"] = json!(true);
    entry
}

/// What shows of an entity: its name, then a smaller `detail`, like “Frank Herbert · American”.
fn name_and(entity_type: &EntityType, detail: &str) -> Value {
    let id = |slug: &str| {
        entity_type
            .properties
            .iter()
            .find(|property| property.slug == slug)
            .map(|property| property.id)
    };

    json!([
        { "property": id("name") },
        { "property": id(detail), "prefix": "· ", "secondary": true },
    ])
}

async fn item_type(
    (singular, plural, gender, slug): (&str, &str, Gender, &str),
    properties: Value,
    templates: Value,
    layout: Value,
) -> laravel::Result<ItemType> {
    // On the heap, like the other writes here: together they would overflow the stack of a debug build.
    let mut item_type = Box::pin(item_types::create(
        singular.to_owned(),
        plural.to_owned(),
        gender,
        slug.to_owned(),
        serde_json::from_value::<Vec<PropertyFields>>(properties)?.into(),
        serde_json::from_value(json!({ "subtitle_position": "below", "templates": templates }))?,
        Some(serde_json::from_value(layout)?),
    ))
    .await?;
    item_type.load(ItemType::properties_in_order()).await?;

    Ok(item_type)
}

/// Make the type use a shared property, first in the left column of its cards.
async fn share_with(item_type: &mut ItemType, shared: &SharedProperty, mut layout: Value) -> laravel::Result<()> {
    let mut properties: Vec<Value> = item_type.properties.iter().map(|property| json!(property)).collect();
    properties.push(json!({ "shared_property_id": shared.id }));
    let properties: Vec<PropertyFields> = serde_json::from_value(properties.into())?;
    Box::pin(item_types::replace_properties(item_type, properties.into(), &[], &[])).await?;

    if let Some(left) = layout["left"].as_array_mut() {
        left.insert(0, json!(shared.slug));
    }
    Box::pin(item_types::replace_layout(item_type, serde_json::from_value(layout)?)).await?;

    item_type.load(ItemType::properties_in_order()).await
}

async fn entity_type(
    (singular, plural, slug): (&str, &str, &str),
    properties: Value,
    templates: Value,
    layout: Value,
    allows_image: bool,
    has_page: bool,
) -> laravel::Result<EntityType> {
    let mut entity_type = Box::pin(entity_types::create(
        Names {
            singular: singular.to_owned(),
            plural: plural.to_owned(),
            gender: Gender::Masculine,
            slug: slug.to_owned(),
        },
        allows_image,
        has_page,
        serde_json::from_value::<Vec<PropertyFields>>(properties)?.into(),
        serde_json::from_value(json!({ "subtitle_position": "below", "templates": templates }))?,
        Some(serde_json::from_value(layout)?),
    ))
    .await?;
    entity_type.load(EntityType::properties).await?;

    Ok(entity_type)
}

/// The id of a new item of `item_type` in the user's collection, with its values by property slug, and its image if
/// any.
async fn item(
    user: &User,
    item_type: &ItemType,
    values: &[(&str, Value)],
    image: Option<&[u8]>,
) -> laravel::Result<Ulid> {
    let fields = fields(&item_type.properties, values);
    let item = Box::pin(items::create(
        user,
        item_type.id,
        SentValues::from(fields).by(user),
        image_change(image),
        None,
    ))
    .await?;

    Ok(item.id)
}

/// The value of a gallery with these parts of the images, each by its place, its width and its height, once sent by the
/// user.
async fn photos(user: &User, parts: &[(&[u8], [u32; 4])]) -> laravel::Result<Value> {
    let mut ids = Vec::with_capacity(parts.len());
    for (source, [x, y, width, height]) in parts {
        let mut part = Cursor::new(Vec::new());
        image::load_from_memory(source)?
            .crop_imm(*x, *y, *width, *height)
            .write_to(&mut part, ImageFormat::Png)?;
        ids.push(galleries::send(user, part.into_inner()).await?.id);
    }

    Ok(json!(ids))
}

fn image_change(contents: Option<&[u8]>) -> ImageChange {
    contents.map_or(ImageChange::Keep, |contents| ImageChange::Replace(contents.to_vec()))
}

async fn author(
    authors: &EntityType,
    name: &str,
    nationality: Option<&str>,
    birth_year: Option<i32>,
    biography: &str,
    portrait: Option<&[u8]>,
) -> laravel::Result<Ulid> {
    entity(
        authors,
        &[
            ("name", json!(name)),
            ("nationality", json!(nationality)),
            ("birth-year", json!(birth_year)),
            ("biography", json!(biography)),
        ],
        portrait,
    )
    .await
}

async fn country(countries: &EntityType, name: &str, continent: &str, capital: &str) -> laravel::Result<Ulid> {
    entity(
        countries,
        &[
            ("name", json!(name)),
            ("continent", json!(continent)),
            ("capital", json!(capital)),
        ],
        None,
    )
    .await
}

async fn publisher(publishers: &EntityType, name: &str, city: &str, country: Ulid) -> laravel::Result<Ulid> {
    entity(
        publishers,
        &[
            ("name", json!(name)),
            ("city", json!(city)),
            ("country", json!([country])),
        ],
        None,
    )
    .await
}

async fn actor(actors: &EntityType, name: &str, nationality: &str) -> laravel::Result<Ulid> {
    entity(
        actors,
        &[("name", json!(name)), ("nationality", json!(nationality))],
        None,
    )
    .await
}

/// The id of a new entity of `entity_type`, with its values by property slug, and its image if any.
async fn entity(entity_type: &EntityType, values: &[(&str, Value)], image: Option<&[u8]>) -> laravel::Result<Ulid> {
    let fields = fields(&entity_type.properties, values);
    let entity = Box::pin(entities::create(
        entity_type.id,
        fields.into(),
        image_change(image),
        None,
        false,
    ))
    .await?;

    Ok(entity.id)
}

/// The `values`, by property slug, as a form sends them: by property id.
fn fields(properties: &[impl TypeProperty], values: &[(&str, Value)]) -> HashMap<String, Value> {
    properties
        .iter()
        .filter_map(|property| {
            let (_, value) = values.iter().find(|(slug, _)| *slug == property.slug())?;
            Some((property.id().to_string(), value.clone()))
        })
        .collect()
}
