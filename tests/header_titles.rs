use std::collections::HashMap;

use app::models::{
    EntityField, EntityType, EntityTypeProperty, Formats, Header, HeaderEntry, HeaderTemplate, IsbnRanges,
    LinkedEntities, LinkedEntity, Locale, PropertyKind, PropertyRules, PropertyValues, SubtitlePosition, TextFormat,
    shown_values,
};
use laravel::model::create;
use laravel::str::{self, Ulid};
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

/// The properties are named rather than numbered, so that the cases read well.
#[derive(Deserialize)]
struct Case {
    case: String,
    templates: Vec<Template>,
    #[serde(default)]
    formats: HashMap<String, TextFormat>,
    values: HashMap<String, Value>,
    /// The entities that the values link to, by the names used there.
    #[serde(default)]
    entities: HashMap<String, Entity>,
    title: Option<String>,
    /// Only when it has one.
    subtitle: Option<String>,
}

#[derive(Deserialize)]
struct Entity {
    title: String,
    values: HashMap<String, Value>,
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
    #[serde(default)]
    fields: Vec<Entry>,
}

/// `resources/js/lib/item-header.test.ts` runs the same cases against `renderHeader`.
#[laravel::test]
async fn a_header_gives_the_same_titles_and_subtitles_as_the_page(_app: Application) -> laravel::Result<()> {
    let cases: Vec<Case> = serde_json::from_str(include_str!("fixtures/header-titles.json")).expect("the cases");
    let mut entity_type = EntityType::factory().create().await?;
    let mut properties: HashMap<&str, EntityTypeProperty> = HashMap::new();
    for (position, name) in (0..).zip(["name", "alias", "number", "born", "authors"]) {
        let property = create!(entity_type.properties() {
            label: name,
            slug: name,
            kind: if name == "born" { PropertyKind::Date } else { PropertyKind::Text },
            required: false,
            position,
        })
        .await?;
        properties.insert(name, property);
    }
    let entity_ids: HashMap<&str, Ulid> = ["frank", "terry", "neil"].map(|name| (name, str::ulid())).into();
    let ids: HashMap<&str, Ulid> = properties.iter().map(|(name, property)| (*name, property.id)).collect();
    let entries = |entries: Vec<Entry>| -> Vec<HeaderEntry> {
        entries
            .into_iter()
            .map(|entry| HeaderEntry {
                property: ids[entry.property.as_str()],
                prefix: entry.prefix,
                suffix: entry.suffix,
                secondary: entry.secondary,
                fields: entry
                    .fields
                    .into_iter()
                    .map(|field| EntityField {
                        property: ids[field.property.as_str()],
                        prefix: field.prefix,
                        suffix: field.suffix,
                        secondary: field.secondary,
                    })
                    .collect(),
            })
            .collect()
    };

    let formats = Formats {
        ranges: IsbnRanges::shipped().clone(),
        locale: Locale::En,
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
        let by_id = |values: HashMap<String, Value>| -> PropertyValues {
            values
                .into_iter()
                .map(|(name, value)| (ids[name.as_str()], with_ids(value, &entity_ids)))
                .collect()
        };
        let values = by_id(case.values);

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

        let entities: LinkedEntities = case
            .entities
            .into_iter()
            .map(|(name, entity)| {
                let linked = LinkedEntity {
                    title: Some(entity.title),
                    values: shown_values(&properties, &by_id(entity.values), &formats),
                };
                (entity_ids[name.as_str()], linked)
            })
            .collect();
        let heading = entity_type
            .header
            .heading(&shown_values(&properties, &values, &formats), &entities);

        assert_eq!(
            (heading.title, heading.subtitle),
            (case.title, case.subtitle),
            "{}",
            case.case
        );
    }

    Ok(())
}

/// The value with the names of its entities replaced by their ids, in a list of links.
fn with_ids(value: Value, ids: &HashMap<&str, Ulid>) -> Value {
    match value {
        Value::Array(links) => links.into_iter().map(|link| with_ids(link, ids)).collect(),
        Value::Object(mut link) => {
            link["entity"] = with_ids(link["entity"].take(), ids);
            Value::Object(link)
        }
        Value::String(name) => match ids.get(name.as_str()) {
            Some(id) => json!(id),
            None => name.into(),
        },
        value => value,
    }
}

#[test]
fn a_long_title_or_subtitle_is_cut_to_fit_its_index() {
    let (first, second) = (str::ulid(), str::ulid());
    let entry = |property| HeaderEntry {
        property,
        prefix: String::new(),
        suffix: String::new(),
        secondary: false,
        fields: vec![],
    };
    let header = Header {
        templates: vec![HeaderTemplate {
            title: vec![entry(first), entry(second)],
            subtitle: vec![entry(second), entry(first)],
        }],
        ..Header::default()
    };
    let values = PropertyValues::from([(first, "é".repeat(255).into()), (second, "é".repeat(255).into())]);

    let heading = header.heading(&values, &LinkedEntities::new());

    assert_eq!(heading.title.map(|title| title.chars().count()), Some(500));
    assert_eq!(heading.subtitle.map(|subtitle| subtitle.chars().count()), Some(500));
}
