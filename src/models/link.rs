//! The links of an item, or of an entity, to entities, through a property of the `entity` kind, and the value that the
//! property may associate with each, like the role of each actor in a film.

use std::collections::HashSet;

use laravel::db;
use laravel::str::Ulid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::property::TEXT_LENGTH;
use crate::models::{PropertyKind, PropertyRules, TypeProperty};

/// What a property associates with each of its entities.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, db::Json)]
pub struct LinkValue {
    /// Checked by `check_entity_types` rather than here, since the whole value is ignored when it doesn't apply.
    pub label: Option<String>,
    /// One that `PropertyKind::fits_link_value`.
    #[validate(invalid = "errors.invalid")]
    pub kind: PropertyKind,
    /// The type of the entities it can be, for `PropertyKind::Entity` only.
    #[validate(invalid = "errors.invalid")]
    pub entity_type_id: Option<Ulid>,
    /// Whether each entity must have one.
    #[serde(default)]
    pub required: bool,
    /// What each value must respect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<PropertyRules>,
}

/// The entity types that a property names: the one it links to, and that of the value it associates with each entity.
pub(super) fn entity_types(linked: Option<Ulid>, value: Option<&LinkValue>) -> impl Iterator<Item = Ulid> + use<> {
    [linked, value.and_then(|value| value.entity_type_id)]
        .into_iter()
        .flatten()
}

/// The entity types that any of `properties` names.
pub(super) fn named_types(properties: &[impl TypeProperty]) -> HashSet<Ulid> {
    properties
        .iter()
        .flat_map(|property| entity_types(property.entity_type(), property.link_value()))
        .collect()
}

/// What holds for a property that names an entity type, given what holds when it links to it: that type can't be
/// deleted.
pub(super) fn names_entity_type(links: db::Condition, entity_type: Ulid) -> db::Condition {
    let id = entity_type.to_string();

    links | db::raw!("link_value ->> 'entity_type_id' = {id}")
}

impl LinkValue {
    /// The error, a translation key, when it has no label or one too long.
    pub(super) fn check_label(&self) -> Result<(), &'static str> {
        match self.label.as_deref() {
            None | Some("") => Err("errors.required"),
            Some(label) if label.chars().count() > TEXT_LENGTH as usize => Err("errors.too_long"),
            Some(_) => Ok(()),
        }
    }

    /// Whether the saved values still fit once this one becomes `other`: a new label or new rules change
    /// nothing.
    pub fn keeps_values(&self, other: Option<&Self>) -> bool {
        other.is_some_and(|other| self.kind == other.kind && self.entity_type_id == other.entity_type_id)
    }
}

/// One entity of a property, with the value associated with it, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub entity: Ulid,
    pub value: Option<Value>,
}

impl Link {
    /// Read a row of a list: `{ "entity": id, "value": … }`, or the plain id of a link without a value, which those
    /// saved before their property associated one still are. `None` for anything else.
    pub fn read(row: &Value) -> Option<Self> {
        let Value::Object(fields) = row else {
            return entity_id(row).map(|entity| Self { entity, value: None });
        };
        if fields.keys().any(|key| key != "entity" && key != "value") {
            return None;
        }

        Some(Self {
            entity: entity_id(fields.get("entity")?)?,
            value: fields.get("value").cloned(),
        })
    }

    /// The links of a property's `value`.
    pub fn in_value(value: &Value) -> impl Iterator<Item = Self> {
        value.as_array().into_iter().flatten().filter_map(Self::read)
    }

    /// The row as it's stored: an object when its property associates a value, a plain id otherwise.
    pub fn stored(self, with_value: bool) -> Value {
        match self.value {
            _ if !with_value => json!(self.entity),
            Some(value) => json!({ "entity": self.entity, "value": value }),
            None => json!({ "entity": self.entity }),
        }
    }
}

/// The entity that `value` names, when it's an id written as the application writes it.
pub fn entity_id(value: &Value) -> Option<Ulid> {
    let text = value.as_str()?;

    text.parse().ok().filter(|id: &Ulid| id.to_string() == text)
}
