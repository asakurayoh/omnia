use std::collections::HashSet;

use laravel::db;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::{InvalidInput, invalid};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::values::{is_empty, is_space};
use crate::models::{NamedProperty, PropertyValues, TypeProperty};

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
}

/// The most characters of a title, so that it fits in an index whatever its characters: PostgreSQL refuses an index
/// entry over 2,704 bytes.
const TITLE_LENGTH: usize = 500;

impl Header {
    /// The title of an item or an entity with these `values`, from the first template whose properties all have one, or
    /// `None` when it's untitled. The page renders it with the same rules, in `resources/js/lib/item-header.ts`, but
    /// whole; both are tested against `tests/fixtures/header-titles.json`.
    pub fn title(&self, values: &PropertyValues) -> Option<String> {
        let template = self.templates.iter().find(|template| template.is_usable(values))?;
        let title = join(&template.title, values);

        Some(title.chars().take(TITLE_LENGTH).collect())
    }

    /// Remove from every template the entries that aren't of one of `properties` that fits a header, then merge the
    /// templates this made identical into the first of them. Returns whether anything was removed. Refuses, with an
    /// error on `properties`, to leave a template without a title.
    pub fn keep_only(&mut self, properties: &[impl TypeProperty]) -> laravel::Result<bool> {
        let kept: HashSet<Ulid> = properties
            .iter()
            .filter(|property| property.kind().fits_header())
            .map(TypeProperty::id)
            .collect();

        let mut removed = false;
        for template in &mut self.templates {
            for zone in [&mut template.title, &mut template.subtitle] {
                let before = zone.len();
                zone.retain(|entry| kept.contains(&entry.property));
                removed |= zone.len() != before;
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

/// The entries' values with their prefixes and suffixes, joined by a single space, unless the joint already has one.
fn join(entries: &[HeaderEntry], values: &PropertyValues) -> String {
    let mut text = String::new();
    for (index, entry) in entries.iter().enumerate() {
        let value = match values.get(&entry.property) {
            Some(Value::String(value)) => value.clone(),
            Some(value) => value.to_string(),
            None => String::new(),
        };
        let part = format!("{}{value}{}", entry.prefix, entry.suffix);
        if index > 0 && !text.ends_with(is_space) && !part.starts_with(is_space) {
            text.push(' ');
        }
        text.push_str(&part);
    }

    text
}

/// A header as a form sends it, naming its properties by slug, since the properties of a new type have no id yet.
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
}

/// The most characters of a prefix or a suffix.
const AFFIX_LENGTH: usize = 20;

impl HeaderFields {
    /// The header with its slugs replaced by the ids of the type's `properties`. A type with a property that fits a
    /// header needs a template, and each template a title. Every property must fit a header and appear once per
    /// template. Affixes are measured here, as validation rules skip text made only of spaces.
    pub fn resolve(self, properties: &[NamedProperty<'_>]) -> laravel::Result<Header> {
        let fit_for_header: Vec<(&str, Ulid)> = properties
            .iter()
            .filter(|(_, kind, _)| kind.fits_header())
            .map(|(slug, _, id)| (*slug, *id))
            .collect();

        let mut errors = InvalidInput::new();
        if self.templates.is_empty() && !fit_for_header.is_empty() {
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
                    for (affix, text) in [("prefix", &entry.prefix), ("suffix", &entry.suffix)] {
                        if text.chars().count() > AFFIX_LENGTH {
                            errors.add(format!("{path}.{affix}"), "errors.too_long");
                        }
                    }

                    let path = format!("{path}.property");
                    let property = fit_for_header.iter().find(|(slug, _)| *slug == entry.property);
                    match property {
                        None => {
                            errors.add(path, "errors.invalid");
                        }
                        Some((_, id)) if !used.insert(*id) => {
                            errors.add(path, "errors.header_property_twice");
                        }
                        Some((_, id)) => resolved.push(HeaderEntry {
                            property: *id,
                            prefix: entry.prefix,
                            suffix: entry.suffix,
                            secondary: entry.secondary,
                        }),
                    }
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
