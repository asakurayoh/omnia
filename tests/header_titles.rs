use std::collections::HashMap;

use app::models::{
    EntityType, EntityTypeProperty, Header, HeaderEntry, HeaderTemplate, PropertyKind, PropertyRules, PropertyValues,
    SubtitlePosition, TextFormat,
};
use laravel::model::create;
use laravel::str::{self, Ulid};
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::Value;

/// The properties are named rather than numbered, so that the cases read well.
#[derive(Deserialize)]
struct Case {
    case: String,
    templates: Vec<Template>,
    #[serde(default)]
    formats: HashMap<String, TextFormat>,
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
    #[serde(default)]
    secondary: bool,
}

/// `resources/js/lib/item-header.test.ts` runs the same cases against `renderHeader`.
#[laravel::test]
async fn a_header_gives_the_same_titles_as_the_page(_app: Application) -> laravel::Result<()> {
    let cases: Vec<Case> = serde_json::from_str(include_str!("fixtures/header-titles.json")).expect("the cases");
    let mut entity_type = EntityType::factory().create().await?;
    let mut properties: HashMap<&str, EntityTypeProperty> = HashMap::new();
    for (position, name) in (0..).zip(["name", "alias", "number"]) {
        let property = create!(entity_type.properties() {
            label: name,
            slug: name,
            kind: PropertyKind::Text,
            required: false,
            position,
        })
        .await?;
        properties.insert(name, property);
    }
    let ids: HashMap<&str, Ulid> = properties.iter().map(|(name, property)| (*name, property.id)).collect();
    let entries = |entries: Vec<Entry>| -> Vec<HeaderEntry> {
        entries
            .into_iter()
            .map(|entry| HeaderEntry {
                property: ids[entry.property.as_str()],
                prefix: entry.prefix,
                suffix: entry.suffix,
                secondary: entry.secondary,
            })
            .collect()
    };

    for case in cases {
        entity_type.header = Header {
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

        let properties: Vec<EntityTypeProperty> = properties
            .iter()
            .map(|(name, property)| EntityTypeProperty {
                rules: case.formats.get(*name).map(|format| PropertyRules {
                    format: Some(*format),
                    ..PropertyRules::default()
                }),
                ..property.clone()
            })
            .collect();

        assert_eq!(entity_type.title_of(&properties, &values), case.title, "{}", case.case);
    }

    Ok(())
}

#[test]
fn a_long_title_is_cut_to_fit_its_index() {
    let (first, second) = (str::ulid(), str::ulid());
    let entry = |property| HeaderEntry {
        property,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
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
