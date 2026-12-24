//! The keys that narrow a search down before the collation compares the texts: they never leave out a text that the
//! collation finds.

use app::models::{Entity, EntityType, Item, ItemType, PropertyKind, PropertyValues, User};
use laravel::Application;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;
use url::form_urlencoded;

/// Titles, each with searches that find it.
const FOUND: [(&str, &[&str]); 10] = [
    ("Les Misérables", &["miserables", "MISÉRABLES", "s mis", "rab"]),
    ("Cœur de pirate", &["coeur", "cœur", "Cœur de"]),
    ("Æon Flux", &["aeon", "æon"]),
    ("Straße nach Łódź", &["strasse", "STRAẞE", "lodz"]),
    ("Smørrebrød", &["smorrebrod"]),
    (
        "Spider-Man: \"No Way\" \\ Home",
        &["spider-man", "man: \"no", "way\" \\ h", "r-m"],
    ),
    ("Война и мир", &["ВОЙНА", "война и"]),
    ("Ὀδύσσεια", &["οδυσσεια", "ΟΔΥΣΣΕΙΑ"]),
    ("العدد ١٢٣٤", &["1234", "١٢٣٤"]),
    ("ドラゴンボール", &["ドラゴン", "どらごん"]),
];

#[laravel::test]
async fn a_search_finds_what_the_collation_finds(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let books = create!(ItemType::factory() { slug: "books" }).await?;
    let title = create!(books.properties() {
        label: "Title",
        slug: "title",
        kind: PropertyKind::Text,
        required: true,
        filterable: true,
        position: 0,
    })
    .await?;
    let authors = create!(EntityType::factory() { slug: "authors" }).await?;
    for (text, _) in FOUND {
        let values = PropertyValues::from([(title.id, json!(text))]);
        create!(Item::factory() { user_id: user.id, item_type_id: books.id, values }).await?;
        create!(Entity::factory() { entity_type_id: authors.id, title: Some(text.to_owned()) }).await?;
    }

    for (text, searches) in FOUND {
        for search in searches {
            let query: String = form_urlencoded::byte_serialize(search.as_bytes()).collect();
            let response = app
                .get(format!("/collection/books?filters[title]={query}"))
                .acting_as(&user)
                .await;
            let page = response.assert_ok().assert_inertia();
            let items = page.prop("items").expect("the page has items")["data"].clone();
            assert_eq!(items.as_array().map(Vec::len), Some(1), "items for {search}");
            assert_eq!(items[0]["values"][title.id.to_string()], text, "items for {search}");

            let entities = Entity::options(&authors, search, &[]).await?;
            let titles: Vec<_> = entities.iter().filter_map(|entity| entity.title.as_deref()).collect();
            assert_eq!(titles, [text], "entities for {search}");
        }
    }

    Ok(())
}

/// Every letter that a search can narrow down with, against the collation itself. The phonetic ligatures, which it
/// takes for two letters, and a lone Greek iota subscript are the known exceptions.
#[laravel::test]
async fn letters_the_collation_takes_for_the_same_have_the_same_key(_app: Application) -> laravel::Result<()> {
    let differing = db::query!(
        "WITH letters AS (
             SELECT chr(code) AS letter
             FROM (SELECT generate_series(1, 1327) UNION SELECT generate_series(1632, 1641)
                   UNION SELECT generate_series(1776, 1785) UNION SELECT generate_series(2406, 2415)
                   UNION SELECT generate_series(7680, 8191)) AS codes (code)
             WHERE code NOT IN (397, 446, 568, 569, 675, 678, 682, 683, 890)
         )
         SELECT string_agg(letter, ' ') AS letters
         FROM letters
         GROUP BY letter COLLATE ignore_case_accents
         HAVING COUNT(DISTINCT search_key(letter)) > 1"
    )
    .select()
    .await?;
    let differing: Vec<String> = differing
        .iter()
        .map(|row| row.try_get("letters"))
        .collect::<Result<_, _>>()?;

    assert_eq!(differing, Vec::<String>::new());

    Ok(())
}
