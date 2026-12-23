//! What the properties of item types and of entity types share: their kinds, the form that edits them, and how a
//! save compares it with the properties a type has.

use std::collections::HashSet;

use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::{Field, InvalidInput, RuleError, ValidationRule, invalid};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{EntityType, LinkValue, PropertyRules, SharedProperty, link, web_address};

/// What a property holds, which decides the field that will edit it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PropertyKind {
    #[default]
    Text,
    LongText,
    Number,
    Boolean,
    /// A web address, with an optional text to show.
    Url,
    /// Links to entities of a type, by id. Only item types have properties of this kind.
    Entity,
}

impl PropertyKind {
    /// Whether a property of this kind may be in a type's header, in a title or a subtitle. A new kind decides it.
    pub fn fits_header(self) -> bool {
        match self {
            Self::Text | Self::Number | Self::Entity => true,
            Self::LongText | Self::Boolean | Self::Url => false,
        }
    }

    /// Whether a property can associate a value of this kind with each of its entities. A new kind decides it.
    pub(super) fn fits_link_value(self) -> bool {
        match self {
            Self::Text | Self::Number | Self::Boolean | Self::Entity => true,
            Self::LongText | Self::Url => false,
        }
    }

    /// The value to store for `value`, not empty, in a property of this kind with these `rules`; the error is a
    /// translation key. A text holds at most 255 characters, a long text has no limit, a number is a whole number, and
    /// a yes/no is `true` or `false`, besides what the rules ask; `web_address` checks an address. With
    /// `accepts_format`, a text that isn't in the format of the rules is stored as typed: nothing else can be accepted.
    /// Links to entities depend on their property and on the entities that exist: `actions::items` checks them. A new
    /// kind decides its own.
    pub fn check(self, value: Value, rules: Option<&PropertyRules>, accepts_format: bool) -> Result<Value, String> {
        let none = PropertyRules::default();
        let rules = rules.unwrap_or(&none);

        match (self, value) {
            (Self::Text | Self::LongText, Value::String(text)) => {
                let length = text.chars().count();
                rules.check_length(length)?;
                if self == Self::Text && length > TEXT_LENGTH as usize {
                    return Err("errors.too_long".into());
                }
                let Some(format) = rules.format else {
                    return Ok(text.into());
                };

                match format.normalize(&text) {
                    Some(normalized) => Ok(normalized.into()),
                    None if accepts_format => Ok(text.into()),
                    None => Err(format.error().into()),
                }
            }
            (Self::Number, Value::Number(number)) => {
                rules.check_number(number.as_i64().ok_or("errors.whole_number")?)?;
                Ok(number.into())
            }
            (Self::Boolean, value @ Value::Bool(_)) => Ok(value),
            (Self::Url, value) => web_address::check(&value),
            (Self::Text | Self::LongText | Self::Number | Self::Boolean | Self::Entity, _) => {
                Err("errors.invalid".into())
            }
        }
    }
}

/// The most characters of a text value.
pub(super) const TEXT_LENGTH: u32 = 255;

/// A property of a type, whatever the type defines.
pub trait TypeProperty {
    fn id(&self) -> Ulid;
    fn label(&self) -> &str;
    fn slug(&self) -> &str;
    fn kind(&self) -> PropertyKind;
    fn required(&self) -> bool;
    fn rules(&self) -> Option<&PropertyRules>;

    /// The type of the entities it links to, if it does.
    fn entity_type(&self) -> Option<Ulid> {
        None
    }
}

/// A property as headers and layouts look it up, by its slug.
pub struct NamedProperty<'a> {
    pub slug: &'a str,
    pub kind: PropertyKind,
    pub id: Ulid,
    /// The type of the entities it links to, if it does.
    pub entity_type: Option<Ulid>,
}

/// The properties by slug, to resolve a header or a layout.
pub fn named(properties: &[impl TypeProperty]) -> Vec<NamedProperty<'_>> {
    properties
        .iter()
        .map(|property| NamedProperty {
            slug: property.slug(),
            kind: property.kind(),
            id: property.id(),
            entity_type: property.entity_type(),
        })
        .collect()
}

/// The properties of a new type by slug, with the `ids` they will take, in the same order.
pub fn named_fields<'a>(fields: &'a [PropertyFields], ids: &[Ulid]) -> Vec<NamedProperty<'a>> {
    fields
        .iter()
        .zip(ids)
        .map(|(field, id)| NamedProperty {
            slug: &field.slug,
            kind: field.kind,
            id: *id,
            entity_type: field.entity_type_id.filter(|_| field.kind == PropertyKind::Entity),
        })
        .collect()
}

/// A property as a form sends it, when creating a type or changing its properties. One that is shared between item
/// types has only its `shared_property_id` and whether it's required: `SharedProperty::fill` gives the rest.
#[laravel::input(fills = SharedProperty)]
pub struct PropertyFields {
    /// The property it changes, or none for a new one.
    #[fill(skip)]
    pub id: Option<Ulid>,
    /// The shared property it uses. Only item types share theirs.
    #[fill(skip)]
    #[validate(invalid = "errors.invalid")]
    pub shared_property_id: Option<Ulid>,
    /// Whether to make it a shared property, for other item types to use too.
    #[fill(skip)]
    #[serde(default)]
    pub share: bool,
    #[serde(default)]
    #[validate(
        required_without(shared_property_id).message("errors.required"),
        max_length(255).message("errors.too_long")
    )]
    pub label: String,
    #[serde(default)]
    #[validate(
        required_without(shared_property_id).message("errors.required"),
        max_length(255).message("errors.too_long"),
        Slug
    )]
    pub slug: String,
    #[serde(default)]
    #[validate(
        required_without(shared_property_id).message("errors.invalid"),
        invalid = "errors.invalid"
    )]
    pub kind: PropertyKind,
    #[fill(skip)]
    #[serde(default)]
    pub required: bool,
    /// The type of the entities it links to, for `PropertyKind::Entity` only.
    #[validate(invalid = "errors.invalid")]
    pub entity_type_id: Option<Ulid>,
    /// Whether an item may link to several entities, for `PropertyKind::Entity` only.
    #[serde(default)]
    pub multiple: bool,
    /// What it associates with each entity, only when an item may link to several.
    pub link_value: Option<LinkValue>,
    /// What its values must respect. Those of another kind are ignored.
    pub rules: Option<PropertyRules>,
}

impl PropertyFields {
    /// Whether the property is shared between item types, or about to be.
    pub(super) fn is_shared(&self) -> bool {
        self.share || self.shared_property_id.is_some()
    }

    /// Take from `shared` what is common to every item type that uses it.
    pub(super) fn copy(&mut self, shared: &SharedProperty) {
        self.label.clone_from(&shared.label);
        self.slug.clone_from(&shared.slug);
        self.kind = shared.kind;
        self.entity_type_id = shared.entity_type_id;
        self.multiple = shared.multiple;
        self.link_value.clone_from(&shared.link_value);
        self.rules.clone_from(&shared.rules);
    }

    /// Check a shared property as a form sends it, under `property`: what `ItemType::save_properties` checks of each
    /// property, besides what depends on the type.
    pub async fn check_shared(&mut self) -> laravel::Result<()> {
        // Without it, the rest is required.
        if self.shared_property_id.is_some() {
            invalid!("property.shared_property_id" => "errors.invalid");
        }
        let fields = std::slice::from_mut(self);
        let path = |_| "property".to_owned();
        check_entity_types(fields, path).await?;

        check_rules(fields, path)
    }
}

/// Where the errors of a property are in the list that a type's form sends.
pub(super) fn path_in_list(index: usize) -> String {
    format!("properties.{index}")
}

/// Lowercase letters and digits, in words joined by single dashes, like `comic-books`: the part of an address that
/// names a type, or the key of a property.
pub struct Slug;

impl ValidationRule for Slug {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if is_slug(value) => Ok(()),
            // Whether it may be missing is up to the field.
            None if field.value.is_none() => Ok(()),
            _ => Err(field.reject("errors.slug_format")),
        }
    }
}

fn is_slug(value: &str) -> bool {
    value.split('-').all(|word| {
        !word.is_empty()
            && word
                .chars()
                .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
    })
}

/// What saving a list of properties does to those a type has.
pub struct PropertyChanges<P> {
    /// The properties left out of the list, to delete.
    pub removed: Vec<P>,
    /// The list in its order, each with the property it changes, or none for a new one.
    pub saved: Vec<(PropertyFields, Option<P>)>,
}

impl<P: TypeProperty> PropertyChanges<P> {
    /// Compare `fields` with the type's `existing` properties. Two properties can't share a slug, a field can't name
    /// the property of another type, the rules must make sense, and the properties in `used`, those with a value
    /// somewhere, can't be deleted. What of them can't change is up to each kind of type.
    pub fn between(
        mut existing: Vec<P>,
        mut fields: Vec<PropertyFields>,
        used: &HashSet<Ulid>,
    ) -> laravel::Result<Self> {
        check_rules(&mut fields, path_in_list)?;

        let mut slugs = HashSet::new();
        for (index, field) in fields.iter().enumerate() {
            if !slugs.insert(field.slug.as_str()) {
                invalid!(format!("properties.{index}.slug") => "errors.slug_taken");
            }
        }

        let kept: HashSet<Ulid> = fields.iter().filter_map(|field| field.id).collect();
        let removed: Vec<P> = existing
            .extract_if(.., |property| !kept.contains(&property.id()))
            .collect();
        if removed.iter().any(|property| used.contains(&property.id())) {
            invalid!("properties" => "errors.property_in_use");
        }

        let mut saved = Vec::with_capacity(fields.len());
        for (index, field) in fields.into_iter().enumerate() {
            let Some(id) = field.id else {
                saved.push((field, None));
                continue;
            };

            let Some(position) = existing.iter().position(|property| property.id() == id) else {
                invalid!(format!("properties.{index}.id") => "errors.invalid");
            };
            saved.push((field, Some(existing.swap_remove(position))));
        }

        Ok(Self { removed, saved })
    }

    /// Whether the texts of a property will be shown in another format.
    pub fn change_formats(&self) -> bool {
        let format = |rules: Option<&PropertyRules>| rules.and_then(|rules| rules.format);

        self.saved.iter().any(|(field, property)| {
            property
                .as_ref()
                .is_some_and(|property| format(property.rules()) != format(field.rules.as_ref()))
        })
    }
}

/// Keep only the rules that fit the kind of each property, and of the value it associates with each entity, and refuse
/// those that make no sense.
fn check_rules(fields: &mut [PropertyFields], path: impl Fn(usize) -> String) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    let mut check = |path: String, kind: PropertyKind, rules: &mut Option<PropertyRules>| {
        *rules = rules.take().and_then(|rules| rules.of_kind(kind));
        for (name, message) in rules.iter().flat_map(|rules| rules.errors(kind)) {
            errors.add(format!("{path}.{name}"), message);
        }
    };

    for (index, field) in fields.iter_mut().enumerate() {
        let path = path(index);
        check(format!("{path}.rules"), field.kind, &mut field.rules);
        if let Some(value) = &mut field.link_value {
            check(format!("{path}.link_value.rules"), value.kind, &mut value.rules);
        }
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(())
}

/// Each property that links to entities needs a type that exists, which can't be deleted until the end of the
/// transaction, and so does a value that is an entity. The others have neither a type nor several values, and only a
/// property that takes several has a value associated with each. `path` gives where the errors of each are.
pub(super) async fn check_entity_types(
    fields: &mut [PropertyFields],
    path: impl Fn(usize) -> String,
) -> laravel::Result<()> {
    for field in fields.iter_mut() {
        if field.kind != PropertyKind::Entity {
            field.entity_type_id = None;
            field.multiple = false;
        }
        if !field.multiple {
            field.link_value = None;
        }
        if let Some(value) = &mut field.link_value
            && value.kind != PropertyKind::Entity
        {
            value.entity_type_id = None;
        }
    }

    let ids: Vec<Ulid> = fields
        .iter()
        .flat_map(|field| link::entity_types(field.entity_type_id, field.link_value.as_ref()))
        .collect();
    let existing: HashSet<Ulid> = EntityType::hold(&ids)
        .await?
        .into_iter()
        .map(|entity_type| entity_type.id)
        .collect();

    let check_type = |kind: PropertyKind, entity_type: Option<Ulid>| match entity_type {
        None if kind == PropertyKind::Entity => Err("errors.required"),
        Some(id) if !existing.contains(&id) => Err("errors.invalid"),
        _ => Ok(()),
    };
    let mut errors = InvalidInput::new();
    for (index, field) in fields.iter().enumerate() {
        let path = path(index);
        if let Err(message) = check_type(field.kind, field.entity_type_id) {
            errors.add(format!("{path}.entity_type_id"), message);
        }
        let Some(value) = &field.link_value else { continue };
        if let Err(message) = value.check_label() {
            errors.add(format!("{path}.link_value.label"), message);
        }
        if !value.kind.fits_link_value() {
            errors.add(format!("{path}.link_value.kind"), "errors.invalid");
        }
        if let Err(message) = check_type(value.kind, value.entity_type_id) {
            errors.add(format!("{path}.link_value.entity_type_id"), message);
        }
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(())
}

/// Whether the properties in both lists changed order, whatever was added or removed around them.
pub fn is_reordered(before: &[Ulid], after: &[Ulid]) -> bool {
    let kept = before.iter().filter(|id| after.contains(id));
    let still_there = after.iter().filter(|id| before.contains(id));

    !kept.eq(still_there)
}

#[cfg(test)]
mod tests {
    use super::is_slug;

    #[test]
    fn slugs_are_lowercase_words_joined_by_dashes() {
        assert!(is_slug("comic-books"));
        assert!(is_slug("vinyl45"));
    }

    #[test]
    fn slugs_reject_other_characters_and_stray_dashes() {
        for value in [
            "Comic",
            "comic_books",
            "-comic",
            "comic-",
            "comic--books",
            "bandes-dessinées",
        ] {
            assert!(!is_slug(value), "{value}");
        }
    }
}
