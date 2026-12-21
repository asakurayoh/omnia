use std::collections::HashMap;

use app::models::{Header, HeaderEntry, HeaderTemplate, PropertyValues, SubtitlePosition};
use laravel::str::{self, Ulid};
use serde::Deserialize;
use serde_json::Value;

/// The properties are named rather than numbered, so that the cases read well.
#[derive(Deserialize)]
struct Case {
    case: String,
    templates: Vec<Template>,
    values: HashMap<String, Value>,
    title: Option<String>,
}

#[derive(Deserialize)]
struct Template {
    title: Vec<Entry>,
    subtitle: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    property: String,
    #[serde(default)]
    prefix: String,
    #[serde(default)]
    suffix: String,
}

/// `resources/js/lib/item-header.test.ts` runs the same cases against `renderHeader`.
#[test]
fn a_header_gives_the_same_titles_as_the_page() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("fixtures/header-titles.json")).expect("the cases");
    let ids: HashMap<&str, Ulid> = ["name", "alias", "number"].map(|name| (name, str::ulid())).into();
    let entries = |entries: Vec<Entry>| -> Vec<HeaderEntry> {
        entries
            .into_iter()
            .map(|entry| HeaderEntry {
                property: ids[entry.property.as_str()],
                prefix: entry.prefix,
                suffix: entry.suffix,
            })
            .collect()
    };

    for case in cases {
        let header = Header {
            subtitle_position: SubtitlePosition::Below,
            templates: case
                .templates
                .into_iter()
                .map(|template| HeaderTemplate {
                    title: entries(template.title),
                    subtitle: entries(template.subtitle),
                })
                .collect(),
        };
        let values: PropertyValues = case
            .values
            .into_iter()
            .map(|(name, value)| (ids[name.as_str()], value))
            .collect();

        assert_eq!(header.title(&values), case.title, "{}", case.case);
    }
}

#[test]
fn a_long_title_is_cut_to_fit_its_index() {
    let (first, second) = (str::ulid(), str::ulid());
    let entry = |property| HeaderEntry {
        property,
        prefix: String::new(),
        suffix: String::new(),
    };
    let header = Header {
        templates: vec![HeaderTemplate {
            title: vec![entry(first), entry(second)],
            subtitle: vec![],
        }],
        ..Header::default()
    };
    let values = PropertyValues::from([(first, "é".repeat(255).into()), (second, "é".repeat(255).into())]);

    assert_eq!(header.title(&values).map(|title| title.chars().count()), Some(500));
}
