//! What the lists compare when they are in the order of titles: the title of the header then its subtitle or, when an
//! administrator chose them, the values of some properties. Each item and each entity stores its own as one text, which
//! `actions` and `Titles` keep in step. See `docs/items.md#sort-title`.

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::str::Ulid;
use laravel::validation::{InvalidInput, invalid};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};

use crate::models::values::is_empty;
use crate::models::{Heading, Link, NamedProperty, PropertyKind, PropertyValues, TypeProperty};
use crate::support::messages::naming;

/// The properties that the items, or the entities, of a type are sorted by, line by line. A line counts only when all
/// its properties have a value. Properties are named by id, as in a header.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, db::Json)]
#[serde(transparent)]
pub struct SortTitle {
    lines: Vec<Vec<Ulid>>,
}

/// The sort titles of entities, by id; those without any are left out.
pub type SortTitles = HashMap<Ulid, String>;

/// Between two parts. The `natural_order` collation puts it before every other character, so that “Dune”, volume 2 comes
/// before “Dune Messiah”, and no part has it.
const SEPARATOR: char = '\t';

/// The most bytes of a sort title, so that it fits in an index entry with the ids before it: PostgreSQL refuses one
/// over 2,704 bytes.
const LENGTH: usize = 2500;

impl SortTitle {
    /// The order that a form sends, with its slugs replaced by the ids of the type's `properties`; `None` when no line
    /// has a property. The empty lines are left out. Each property must fit a sort title, and is there once.
    pub fn resolve(lines: Vec<Vec<String>>, properties: &[NamedProperty<'_>]) -> laravel::Result<Option<Self>> {
        let mut errors = InvalidInput::new();
        let mut used = HashSet::new();
        let mut resolved = Vec::with_capacity(lines.len());
        for (index, line) in lines.into_iter().filter(|line| !line.is_empty()).enumerate() {
            let mut ids = Vec::with_capacity(line.len());
            for (position, slug) in line.into_iter().enumerate() {
                let path = format!("sort_title.{index}.{position}");
                let fitting = |known: &&NamedProperty<'_>| known.slug == slug && known.kind.fits_sort_title();
                let Some(property) = properties.iter().find(fitting).filter(|known| !known.multiple) else {
                    errors.add(path, "errors.invalid");
                    continue;
                };
                if property.links_to_own_type {
                    errors.add(path, naming("errors.sort_title_own_type", [property.label]));
                } else if used.insert(property.id) {
                    ids.push(property.id);
                } else {
                    errors.add(path, "errors.sort_title_property_twice");
                }
            }
            resolved.push(ids);
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }

        Ok(Self::of_lines(resolved))
    }

    /// `None` without any line that has a property.
    fn of_lines(mut lines: Vec<Vec<Ulid>>) -> Option<Self> {
        lines.retain(|line| !line.is_empty());

        (!lines.is_empty()).then_some(Self { lines })
    }

    /// Whether a line has `property`.
    pub fn has(&self, property: Ulid) -> bool {
        self.lines.iter().flatten().any(|known| *known == property)
    }

    /// The order with only those of `properties` that fit a sort title, `None` when no line is left.
    pub fn keeping(mut self, properties: &[impl TypeProperty]) -> Option<Self> {
        let fits = |id: &Ulid| {
            properties
                .iter()
                .any(|property| property.id() == *id && property.fits_sort_title())
        };
        for line in &mut self.lines {
            line.retain(fits);
        }

        Self::of_lines(self.lines)
    }

    /// Refuse an order that needs itself through `property`, with an error where it is.
    pub fn refuse_loop(&self, property: &impl TypeProperty) -> laravel::Result<()> {
        for (index, line) in self.lines.iter().enumerate() {
            if let Some(position) = line.iter().position(|id| *id == property.id()) {
                invalid!(
                    format!("sort_title.{index}.{position}")
                        => naming("errors.sort_title_loop", [property.label()])
                );
            }
        }

        Ok(())
    }

    /// The parts of the lines whose properties all have one, in their order.
    fn parts(&self, properties: &[impl TypeProperty], values: &PropertyValues, linked: &SortTitles) -> Vec<String> {
        let part = |id: &Ulid| {
            let property = properties.iter().find(|property| property.id() == *id)?;
            let value = values.get(id).filter(|value| !is_empty(value))?;

            part_of(property.kind(), value, linked)
        };

        self.lines
            .iter()
            .filter_map(|line| line.iter().map(part).collect::<Option<Vec<String>>>())
            .flatten()
            .collect()
    }
}

/// What the lists compare for an item or an entity with these `values`, which link to entities sorted by `linked`: the
/// complete lines of the `custom` order of its type or, without any, the title then the subtitle of its `heading`.
/// `None` when it has neither.
pub(super) fn stored(
    custom: Option<&SortTitle>,
    properties: &[impl TypeProperty],
    values: &PropertyValues,
    linked: &SortTitles,
    heading: &Heading,
) -> Option<String> {
    let mut parts = custom.map_or_else(Vec::new, |custom| custom.parts(properties, values, linked));
    if parts.is_empty() {
        let title = heading.title.as_deref()?;
        parts.extend(
            [Some(title), heading.subtitle.as_deref()]
                .into_iter()
                .flatten()
                .map(unseparated),
        );
    }
    let mut text = parts.join(&SEPARATOR.to_string());
    text.truncate(text.floor_char_boundary(LENGTH));

    Some(text)
}

/// A value as the `natural_order` collation compares it, `None` for a link to an entity that has no sort title. A new kind
/// decides its own, if it `fits_sort_title`.
fn part_of(kind: PropertyKind, value: &Value, linked: &SortTitles) -> Option<String> {
    match (kind, value) {
        // Dates are stored in the order of their digits, a year before its months.
        (PropertyKind::Text | PropertyKind::Date, Value::String(text)) => Some(unseparated(text)),
        (PropertyKind::Number, Value::Number(number)) => Some(comparable(number)),
        (PropertyKind::Boolean, Value::Bool(value)) => Some(u8::from(*value).to_string()),
        // An empty part ends those of the entity: what follows never mixes with one more part of a namesake.
        (PropertyKind::Entity, value) => {
            let link = Link::in_value(value).next()?;

            Some(format!("{}{SEPARATOR}", linked.get(&link.entity)?))
        }
        (
            PropertyKind::Text
            | PropertyKind::LongText
            | PropertyKind::Number
            | PropertyKind::Boolean
            | PropertyKind::Date
            | PropertyKind::Url
            | PropertyKind::Gallery
            | PropertyKind::Item,
            _,
        ) => None,
    }
}

fn unseparated(text: &str) -> String {
    text.replace(SEPARATOR, " ")
}

/// How many decimals of a number count.
const DECIMALS: u32 = 6;

/// A number as `natural_order` puts it in its place: it compares each run of digits as a whole number, and knows neither
/// decimals nor signs. The decimals always have the same length, and a negative number is what is left of a larger one,
/// after a hyphen, which comes before every digit.
fn comparable(number: &Number) -> String {
    const UNIT: i128 = 10_i128.pow(DECIMALS);
    // Farther from zero than any number, once in units.
    const LARGEST: i128 = 10_i128.pow(26);

    let units = match (number.as_i128(), number.as_f64()) {
        (Some(whole), _) => whole * UNIT,
        #[expect(clippy::cast_possible_truncation, reason = "a cast stops at the limits of the type")]
        (None, Some(decimal)) => (decimal * UNIT as f64).round() as i128,
        (None, None) => 0,
    }
    .clamp(1 - LARGEST, LARGEST - 1);

    if units < 0 {
        format!("-{}", LARGEST + units)
    } else if units % UNIT == 0 {
        (units / UNIT).to_string()
    } else {
        format!("{}.{:0width$}", units / UNIT, units % UNIT, width = DECIMALS as usize)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::comparable;

    fn written(value: &Value) -> String {
        comparable(value.as_number().expect("a number"))
    }

    #[test]
    fn a_whole_number_is_written_as_it_is() {
        assert_eq!(written(&json!(0)), "0");
        assert_eq!(written(&json!(1965)), "1965");
        assert_eq!(written(&json!(i64::MAX)), i64::MAX.to_string());
    }

    #[test]
    fn decimals_always_have_the_same_length() {
        assert_eq!(written(&json!(1.25)), "1.250000");
        assert_eq!(written(&json!(0.000_001)), "0.000001");
        assert_eq!(written(&json!(2.0)), "2");
    }

    #[test]
    fn a_smaller_negative_number_has_fewer_left() {
        let order = [json!(i64::MIN), json!(-10), json!(-1.5), json!(-1.25), json!(-1)].map(|value| written(&value));

        assert!(
            order
                .iter()
                .all(|text| text.starts_with('-') && text.len() == order[0].len())
        );
        assert!(order.is_sorted(), "{order:?}");
    }
}
