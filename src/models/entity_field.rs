//! The fields of an entity that what links to it shows in its place, like the name and the nationality of an author in
//! the subtitle of a book.

use std::collections::{HashMap, HashSet};

use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::Value;

use crate::models::values::{is_empty, is_space};
use crate::models::{EntityType, EntityTypeProperty, NamedProperty, PropertyKind, PropertyValues};

/// A property of an entity type, with the text around its value, and how it looks. Forms send the same shape: unlike
/// the properties of a type being created, those of an entity type have their ids already.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntityField {
    #[validate(required.message("errors.invalid"), invalid = "errors.invalid")]
    pub property: Ulid,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub suffix: String,
    /// Whether the page shows it smaller and paler, affixes included.
    #[serde(default)]
    pub secondary: bool,
}

/// The most characters of a prefix or a suffix.
const AFFIX_LENGTH: usize = 20;

/// Refuse affixes that are too long, with an error under `path`. They are measured here, as validation rules skip text
/// made only of spaces.
pub(super) fn check_affixes(prefix: &str, suffix: &str, path: &str, errors: &mut InvalidInput) {
    for (affix, text) in [("prefix", prefix), ("suffix", suffix)] {
        if text.chars().count() > AFFIX_LENGTH {
            errors.add(format!("{path}.{affix}"), "errors.too_long");
        }
    }
}

/// The properties of entity types that can be a field, by entity type.
#[derive(Debug, Default)]
pub struct FieldChoices(HashMap<Ulid, HashSet<Ulid>>);

impl FieldChoices {
    /// Those of `entity_types`, which can't change until the end of the transaction. They are the properties that fit a
    /// header, but for links to other entities: fields go one level deep only.
    pub async fn of(entity_types: impl IntoIterator<Item = Ulid>) -> laravel::Result<Self> {
        let ids: Vec<Ulid> = entity_types.into_iter().collect();
        if ids.is_empty() {
            return Ok(Self::default());
        }

        EntityType::hold(&ids).await?;
        let properties = EntityTypeProperty::query()
            .filter(EntityTypeProperty::entity_type_id.is_in(&ids))
            .get()
            .await?;

        let mut choices: HashMap<Ulid, HashSet<Ulid>> = HashMap::new();
        for property in properties {
            if property.kind.fits_header() && property.kind != PropertyKind::Entity {
                choices.entry(property.entity_type_id).or_default().insert(property.id);
            }
        }

        Ok(Self(choices))
    }

    /// Those of the entity types that `properties` link to.
    pub async fn linked_by(properties: &[NamedProperty<'_>]) -> laravel::Result<Self> {
        Self::of(properties.iter().filter_map(|property| property.entity_type)).await
    }

    /// Every property that can be a field.
    pub fn properties(&self) -> HashSet<Ulid> {
        self.0.values().flatten().copied().collect()
    }

    fn allows(&self, entity_type: Option<Ulid>, property: Ulid) -> bool {
        entity_type
            .and_then(|entity_type| self.0.get(&entity_type))
            .is_some_and(|properties| properties.contains(&property))
    }

    /// Refuse, with errors under `path`, the `fields` that `entity_type` doesn't have, or has twice. Without an entity
    /// type, none is accepted.
    pub fn check(&self, entity_type: Option<Ulid>, fields: &[EntityField], path: &str, errors: &mut InvalidInput) {
        let mut used = HashSet::new();
        for (index, field) in fields.iter().enumerate() {
            let path = format!("{path}.{index}");
            check_affixes(&field.prefix, &field.suffix, &path, errors);
            if !self.allows(entity_type, field.property) {
                errors.add(format!("{path}.property"), "errors.invalid");
            } else if !used.insert(field.property) {
                errors.add(format!("{path}.property"), "errors.entity_field_twice");
            }
        }
    }

    /// Drop the `fields` that `entity_type` doesn't have. Returns whether there were any.
    pub fn keep(&self, entity_type: Option<Ulid>, fields: &mut Vec<EntityField>) -> bool {
        let before = fields.len();
        fields.retain(|field| self.allows(entity_type, field.property));

        fields.len() != before
    }
}

/// An entity as what links to it shows it: its title, `None` when it's untitled, and the values of its fields.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LinkedEntity {
    pub title: Option<String>,
    pub values: PropertyValues,
}

/// Entities by id.
pub type LinkedEntities = HashMap<Ulid, LinkedEntity>;

impl LinkedEntity {
    /// One that is only named, without any of its values.
    pub fn named(title: Option<String>) -> Self {
        Self {
            title,
            values: PropertyValues::new(),
        }
    }

    /// Its `fields` that have a value, or its title when none has: an untitled entity has no text.
    pub(super) fn text(&self, fields: &[EntityField]) -> String {
        let filled: Vec<String> = fields
            .iter()
            .filter_map(|field| {
                let value = self.values.get(&field.property).filter(|value| !is_empty(value))?;
                Some(format!("{}{}{}", field.prefix, value_text(value), field.suffix))
            })
            .collect();

        if filled.is_empty() {
            self.title.clone().unwrap_or_default()
        } else {
            join(filled)
        }
    }
}

pub(super) fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

/// The parts joined by a single space, unless the joint already has one.
pub(super) fn join(parts: impl IntoIterator<Item = String>) -> String {
    let mut text = String::new();
    for (index, part) in parts.into_iter().enumerate() {
        if index > 0 && !text.ends_with(is_space) && !part.starts_with(is_space) {
            text.push(' ');
        }
        text.push_str(&part);
    }

    text
}
