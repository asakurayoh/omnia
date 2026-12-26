use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::{InvalidInput, invalid};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::entity_field::{check_affixes, join, value_text};
use crate::models::values::is_empty;
use crate::models::{
    EntityField, FieldChoices, Formats, Link, LinkedEntities, NamedProperty, PropertyValues, SortTitle, TypeProperty,
    shown_values,
};
use crate::support::messages::naming;

/// How the items, or the entities, of a type present themselves: the first template whose properties all have a value
/// gives their title and subtitle. Properties are named by id, which stays the same when they're renamed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct Header {
    pub subtitle_position: SubtitlePosition,
    pub templates: Vec<HeaderTemplate>,
}

/// Where the subtitle shows, for every template of the type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SubtitlePosition {
    #[default]
    Below,
    Above,
}

/// One way to present an item or an entity: the properties of its title and of its subtitle, in their order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeaderTemplate {
    pub title: Vec<HeaderEntry>,
    pub subtitle: Vec<HeaderEntry>,
}

/// A property in a title or a subtitle, with the text around its value there, and how it looks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeaderEntry {
    pub property: Ulid,
    pub prefix: String,
    pub suffix: String,
    /// Whether the page shows it smaller and paler, affixes included. Headers stored before this choice don't have it.
    #[serde(default)]
    pub secondary: bool,
    /// What it shows of each entity, only when the property links to some; their titles when it's empty. The display is
    /// then each field's, and `secondary` is `false`. Headers stored before this choice don't have it.
    #[serde(default)]
    pub fields: Vec<EntityField>,
}

/// The title and the subtitle of an item or an entity, as texts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heading {
    /// `None` when it's untitled.
    pub title: Option<String>,
    pub subtitle: Option<String>,
}

/// A type whose header gives its items, or its entities, their title and their subtitle.
pub trait HeadedType {
    type Property: TypeProperty;

    fn id(&self) -> Ulid;
    fn header(&self) -> &Header;
    fn sort_title(&self) -> Option<&SortTitle>;

    /// Its properties, which are loaded.
    fn own_properties(&self) -> &[Self::Property];

    /// What its header gives to an item or an entity with these `values`, which link to `linked`, in the formats of its
    /// properties.
    fn heading_of(&self, values: &PropertyValues, linked: &LinkedEntities, formats: &Formats) -> Heading {
        self.header()
            .heading(&shown_values(self.own_properties(), values, formats), linked)
    }
}

/// The most characters of a title, or of a subtitle, so that it fits in an index whatever its characters: PostgreSQL
/// refuses an index entry over 2,704 bytes.
const TITLE_LENGTH: usize = 500;

impl Header {
    /// The title and the subtitle of an item or an entity with these `values`, which link to `entities`, from the first
    /// template whose properties all have one; neither when none is usable. The page renders them with the same rules,
    /// in `resources/js/lib/item-header.ts`, but whole; both are tested against `tests/fixtures/header-titles.json`. An
    /// untitled entity has no text here, so the title does without it, and there is none when nothing else is in it:
    /// only the page can say “Untitled author”.
    pub fn heading(&self, values: &PropertyValues, entities: &LinkedEntities) -> Heading {
        let Some(template) = self.used_by(values) else {
            return Heading::default();
        };
        let text = |zone: &[HeaderEntry]| -> Option<String> {
            let text = join(
                zone.iter()
                    .filter_map(|entry| entry.text(values.get(&entry.property), entities)),
            );

            (!text.is_empty()).then(|| text.chars().take(TITLE_LENGTH).collect())
        };

        Heading {
            title: text(&template.title),
            subtitle: text(&template.subtitle),
        }
    }

    /// The entries of the titles and the subtitles of every template.
    fn entries(&self) -> impl Iterator<Item = &HeaderEntry> {
        self.templates
            .iter()
            .flat_map(|template| template.title.iter().chain(&template.subtitle))
    }

    /// Whether `property` alone makes the title of an item or an entity with these values.
    pub fn is_title_of(&self, property: Ulid, values: &PropertyValues) -> bool {
        self.used_by(values)
            .is_some_and(|template| template.title.iter().all(|entry| entry.property == property))
    }

    /// The first template whose properties all have a value.
    fn used_by(&self, values: &PropertyValues) -> Option<&HeaderTemplate> {
        self.templates.iter().find(|template| template.is_usable(values))
    }

    /// The fields that the templates show of the entities they link to; one may be there several times.
    pub fn fields(&self) -> impl Iterator<Item = &EntityField> {
        self.entries().flat_map(|entry| &entry.fields)
    }

    /// Whether a template has `property`.
    pub fn shows(&self, property: Ulid) -> bool {
        self.entries().any(|entry| entry.property == property)
    }

    /// Whether the title of a template has `property`.
    pub fn titles_show(&self, property: Ulid) -> bool {
        self.templates
            .iter()
            .flat_map(|template| &template.title)
            .any(|entry| entry.property == property)
    }

    /// Whether a template has one of `properties`, or shows one of an entity it links to.
    pub fn shows_any(&self, properties: &HashSet<Ulid>) -> bool {
        self.entries().any(|entry| {
            properties.contains(&entry.property)
                || entry.fields.iter().any(|field| properties.contains(&field.property))
        })
    }

    /// Refuse a header whose title needs itself through `property`, with an error where it's first in a title.
    pub fn refuse_loop(&self, property: &impl TypeProperty) -> laravel::Result<()> {
        for (index, template) in self.templates.iter().enumerate() {
            if let Some(position) = template.title.iter().position(|entry| entry.property == property.id()) {
                invalid!(
                    format!("header.templates.{index}.title.{position}.property")
                        => naming("errors.header_loop", [property.label()])
                );
            }
        }

        Ok(())
    }

    /// Whether `property` is the whole title of a template, which would have none without it.
    pub fn is_titled_only_by(&self, property: Ulid) -> bool {
        self.templates
            .iter()
            .any(|template| template.title.iter().all(|entry| entry.property == property))
    }

    /// Remove from every template the entries that aren't of one of `properties` that fits a header, and the fields
    /// that aren't in `choices` for the entity type of their property, then merge the templates this made identical
    /// into the first of them. Returns whether anything was removed. Refuses, with an error on `properties`, to leave a
    /// template without a title.
    pub fn keep_only(&mut self, properties: &[impl TypeProperty], choices: &FieldChoices) -> laravel::Result<bool> {
        let kept: HashMap<Ulid, Option<Ulid>> = properties
            .iter()
            .filter(|property| property.fits_header())
            .map(|property| (property.id(), property.entity_type()))
            .collect();

        let mut removed = false;
        for template in &mut self.templates {
            for zone in [&mut template.title, &mut template.subtitle] {
                let before = zone.len();
                zone.retain(|entry| kept.contains_key(&entry.property));
                removed |= zone.len() != before;
                for entry in zone {
                    removed |= choices.keep(kept[&entry.property], &mut entry.fields);
                }
            }

            if template.title.is_empty() {
                invalid!("properties" => "errors.header_title_emptied");
            }
        }

        if removed {
            let mut merged = Vec::with_capacity(self.templates.len());
            for template in self.templates.drain(..) {
                if !merged.contains(&template) {
                    merged.push(template);
                }
            }
            self.templates = merged;
        }

        Ok(removed)
    }
}

impl HeaderTemplate {
    fn is_usable(&self, values: &PropertyValues) -> bool {
        !self.title.is_empty()
            && self
                .title
                .iter()
                .chain(&self.subtitle)
                .all(|entry| values.get(&entry.property).is_some_and(|value| !is_empty(value)))
    }
}

impl HeaderEntry {
    /// The value with its prefix and suffix. Links show each of their entities once, separated by commas; `None` when
    /// none of them has a text.
    fn text(&self, value: Option<&Value>, entities: &LinkedEntities) -> Option<String> {
        let value = match value {
            Some(Value::Array(links)) => {
                let mut shown = HashSet::new();
                links
                    .iter()
                    .filter_map(Link::read)
                    .filter(|link| shown.insert(link.entity))
                    .filter_map(|link| entities.get(&link.entity))
                    .map(|entity| entity.text(&self.fields))
                    .filter(|text| !text.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ")
            }
            Some(value) => value_text(value),
            None => String::new(),
        };

        (!value.is_empty()).then(|| format!("{}{value}{}", self.prefix, self.suffix))
    }
}

/// A header as a form sends it, naming its properties by slug, since the properties of a new type have no id yet. The
/// fields of their entities are named by id.
#[laravel::input]
pub struct HeaderFields {
    #[validate(required.message("errors.invalid"), invalid = "errors.invalid")]
    pub subtitle_position: SubtitlePosition,
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    pub templates: Vec<TemplateFields>,
}

/// A template as a form sends it.
#[laravel::input]
pub struct TemplateFields {
    #[serde(default)]
    pub title: Vec<EntryFields>,
    #[serde(default)]
    pub subtitle: Vec<EntryFields>,
}

/// A property of a title or a subtitle. Its prefix and suffix are kept as typed, spaces included: they decide where
/// the space between two values goes.
#[laravel::input]
pub struct EntryFields {
    #[validate(required.message("errors.invalid"))]
    pub property: String,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub suffix: String,
    #[serde(default)]
    pub secondary: bool,
    #[serde(default)]
    pub fields: Vec<EntityField>,
}

impl HeaderFields {
    /// The header with its slugs replaced by the ids of the type's `properties`, without the templates that have no
    /// property: the errors count the others, as the page does, which leaves them out before sending. A type with a
    /// property that fits a header needs a template, and each template a title. Every property must fit a header and
    /// appear once per template, and its fields must be in `choices`, for the entity type it links to.
    pub fn resolve(mut self, properties: &[NamedProperty<'_>], choices: &FieldChoices) -> laravel::Result<Header> {
        let fit_for_header: Vec<&NamedProperty<'_>> = properties
            .iter()
            .filter(|property| property.kind.fits_header())
            .collect();
        let can_have_title = fit_for_header.iter().any(|property| !property.links_to_own_type);

        self.templates
            .retain(|template| !template.title.is_empty() || !template.subtitle.is_empty());

        let mut errors = InvalidInput::new();
        if self.templates.is_empty() && can_have_title {
            errors.add("header.templates", "errors.header_templates_required");
        }

        let mut templates = Vec::with_capacity(self.templates.len());
        for (index, template) in self.templates.into_iter().enumerate() {
            if template.title.is_empty() {
                errors.add(
                    format!("header.templates.{index}.title"),
                    "errors.header_title_required",
                );
            }

            let mut used = HashSet::new();
            let mut zone = |name: &str, entries: Vec<EntryFields>| -> Vec<HeaderEntry> {
                let mut resolved = Vec::with_capacity(entries.len());
                for (position, entry) in entries.into_iter().enumerate() {
                    let path = format!("header.templates.{index}.{name}.{position}");
                    check_affixes(&entry.prefix, &entry.suffix, &path, &mut errors);

                    let Some(property) = fit_for_header.iter().find(|known| known.slug == entry.property) else {
                        errors.add(format!("{path}.property"), "errors.invalid");
                        continue;
                    };
                    if property.links_to_own_type {
                        errors.add(
                            format!("{path}.property"),
                            naming("errors.header_own_type", [property.label]),
                        );
                        continue;
                    }
                    if !used.insert(property.id) {
                        errors.add(format!("{path}.property"), "errors.header_property_twice");
                        continue;
                    }
                    choices.check(
                        property.entity_type,
                        &entry.fields,
                        &format!("{path}.fields"),
                        &mut errors,
                    );
                    resolved.push(HeaderEntry {
                        property: property.id,
                        prefix: entry.prefix,
                        suffix: entry.suffix,
                        secondary: entry.secondary && entry.fields.is_empty(),
                        fields: entry.fields,
                    });
                }
                resolved
            };
            let title = zone("title", template.title);
            let subtitle = zone("subtitle", template.subtitle);
            templates.push(HeaderTemplate { title, subtitle });
        }

        if !errors.is_empty() {
            return Err(errors.into());
        }

        Ok(Header {
            subtitle_position: self.subtitle_position,
            templates,
        })
    }
}
