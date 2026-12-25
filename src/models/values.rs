//! The values of items and of entities, by property: what a form may send, and what the activity log keeps of their
//! type.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::iter;

use laravel::db;
use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};
use spatie_activitylog::ActivityDraft;

use crate::models::{Formats, Gender, Link, LinkValue, PartialDate, PropertyKind, TypeProperty, TypeRules, User};

/// The values of an item or an entity, keyed by property id. Empty values are left out; `0` and `false` are values.
pub type PropertyValues = BTreeMap<Ulid, Value>;

/// The values as a form sends them.
#[derive(Clone, Debug, Default)]
pub struct SentValues {
    /// By property id.
    pub fields: HashMap<String, Value>,
    /// The values to save even if they aren't in the format of their property: its id, or `<property id>.<row>` for a
    /// value associated with an entity. Any other error still refuses them.
    pub accepted: HashSet<String>,
    /// The id of the user who sends them, the only one whose images just sent a gallery can take; none without them.
    pub sender: Option<u64>,
    /// The item or the entity, by id, whose galleries they copy images of, and whose links to items they can have: one
    /// that the user can see, of the same type.
    pub copied_from: Option<Ulid>,
}

impl SentValues {
    pub fn by(mut self, sender: &User) -> Self {
        self.sender = Some(sender.id);
        self
    }

    pub fn copied_from(mut self, original: Option<Ulid>) -> Self {
        self.copied_from = original;
        self
    }
}

impl From<HashMap<String, Value>> for SentValues {
    fn from(fields: HashMap<String, Value>) -> Self {
        Self {
            fields,
            ..Self::default()
        }
    }
}

/// Why a value is refused, as translation keys: the whole of it, or some rows of a list, by their position.
pub enum ValueError {
    Whole(String),
    Rows(Vec<(usize, String)>),
}

impl From<String> for ValueError {
    fn from(message: String) -> Self {
        Self::Whole(message)
    }
}

impl From<&'static str> for ValueError {
    fn from(message: &'static str) -> Self {
        Self::Whole(message.into())
    }
}

/// The values a form sent, keyed by property id, checked against the type's `properties`: each must be one of them and
/// pass `check`, which gives the value to store, and the required ones must have a value. Empty values are dropped. The
/// `rules` that the properties break are errors too, whether or not the values have others: see `TypeRules::errors`.
/// The links to items aren't values: `actions::item_links` has already taken them out, and `errors` starts with theirs.
/// Errors are keyed `values.<property id>`, or `values.<property id>.<row>` in a list, so they show under their field.
pub fn resolve_values<P: TypeProperty>(
    properties: &[P],
    rules: Option<&TypeRules>,
    mut fields: HashMap<String, Value>,
    mut errors: InvalidInput,
    check: impl Fn(&P, Value) -> Result<Value, ValueError>,
) -> laravel::Result<PropertyValues> {
    let mut values = PropertyValues::new();
    let broken = rules.map(|rules| rules.errors(properties, |id| fields.get(&id.to_string())));

    for property in properties
        .iter()
        .filter(|property| property.kind() != PropertyKind::Item)
    {
        let field = format!("values.{}", property.id());
        match fields.remove(&property.id().to_string()) {
            Some(value) if !is_empty(&value) => match check(property, value) {
                Ok(value) => {
                    values.insert(property.id(), value);
                }
                Err(ValueError::Whole(message)) => {
                    errors.add(field, message);
                }
                Err(ValueError::Rows(rows)) => {
                    for (row, message) in rows {
                        errors.add(format!("{field}.{row}"), message);
                    }
                }
            },
            _ if property.required() => {
                errors.add(field, "errors.required");
            }
            _ => {}
        }
    }

    for key in fields.into_keys() {
        errors.add(format!("values.{key}"), "errors.invalid");
    }

    for (field, message) in broken.into_iter().flatten() {
        errors.add(field, message);
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(values)
}

/// The values as a title shows them: the texts in the format of their property, the dates in words, the others as they
/// are.
pub fn shown_values(properties: &[impl TypeProperty], values: &PropertyValues, formats: &Formats) -> PropertyValues {
    let mut shown = values.clone();
    for property in properties {
        let Some(Value::String(text)) = shown.get_mut(&property.id()) else {
            continue;
        };
        if property.kind() == PropertyKind::Date {
            if let Some(date) = PartialDate::parse(text) {
                *text = date.show(formats.locale);
            }
        } else if let Some(format) = property.rules().and_then(|rules| rules.format) {
            *text = format.show(text, &formats.ranges);
        }
    }

    shown
}

/// The ids of the entities that `values` name, through any of the `properties` of their type: those they link to, and
/// those associated with them.
pub fn entity_ids(properties: &[impl TypeProperty], values: &PropertyValues) -> Vec<Ulid> {
    properties
        .iter()
        .filter_map(|property| Some(property.entities_in(values.get(&property.id())?)))
        .flatten()
        .collect()
}

/// The values with every link in the shape its property stores now, to compare them with new ones: those saved before
/// the property associated a value are plain ids.
pub fn as_stored_now(properties: &[impl TypeProperty], values: &PropertyValues) -> PropertyValues {
    let mut values = values.clone();
    for property in properties.iter().filter(|property| property.link_value().is_some()) {
        if let Some(Value::Array(rows)) = values.get_mut(&property.id()) {
            for row in rows {
                if let Some(link) = Link::read(row) {
                    *row = link.stored(true);
                }
            }
        }
    }

    values
}

/// Only `null`, a text of nothing but spaces and a list without entities are empty, as in
/// `resources/js/lib/item-header.ts`.
pub fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.chars().all(is_space),
        Value::Array(list) => list.is_empty(),
        _ => false,
    }
}

/// What JavaScript's `trim` and `\s` take for a space, so that the server and the page agree.
pub(super) fn is_space(character: char) -> bool {
    character == '\u{feff}' || (character.is_whitespace() && character != '\u{85}')
}

/// Rows of an id, `key`, and its `count`, by id.
pub(super) fn counts(rows: Vec<db::Row>) -> laravel::Result<HashMap<Ulid, u64>> {
    let mut counts = HashMap::with_capacity(rows.len());
    for row in rows {
        let key: String = row.try_get("key")?;
        let count: i64 = row.try_get("count")?;
        if let Ok(id) = key.parse() {
            counts.insert(id, count.unsigned_abs());
        }
    }

    Ok(counts)
}

/// Keep in an entry of the activity log the type of its item or entity and the labels of its properties as they were,
/// so it still reads once they're renamed or gone, with which of them hold dates and what they associate with their
/// entities. `id_key` is where the page looks for the type's id.
pub(super) fn log_type(
    activity: &mut ActivityDraft,
    (id_key, id): (&str, Ulid),
    singular: &str,
    gender: Gender,
    properties: Option<&[impl TypeProperty]>,
) -> spatie_activitylog::Result<()> {
    activity.properties.insert(id_key.into(), id.to_string().into());
    activity.properties.insert("singular".into(), singular.into());
    activity
        .properties
        .insert("gender".into(), serde_json::to_value(gender)?);
    if let Some(properties) = properties {
        let labels: Map<String, Value> = properties
            .iter()
            .flat_map(|property| {
                let own = (property.id().to_string(), property.label().into());
                // As `LinkField` writes it.
                let other = property
                    .other_label()
                    .map(|label| (format!("{}.other", property.id()), label.into()));

                iter::once(own).chain(other)
            })
            .collect();
        activity.properties.insert("labels".into(), labels.into());

        let dates: Vec<Value> = properties
            .iter()
            .filter(|property| property.kind() == PropertyKind::Date)
            .map(|property| property.id().to_string().into())
            .collect();
        if !dates.is_empty() {
            activity.properties.insert("dates".into(), dates.into());
        }

        let link_values: Map<String, Value> = properties
            .iter()
            .filter_map(|property| {
                let LinkValue { label, kind, .. } = property.link_value()?;
                Some((property.id().to_string(), json!({ "label": label, "kind": kind })))
            })
            .collect();
        if !link_values.is_empty() {
            activity.properties.insert("link_values".into(), link_values.into());
        }
    }

    Ok(())
}
