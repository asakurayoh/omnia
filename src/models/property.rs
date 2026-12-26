//! What the properties of item types and of entity types share: their kinds, the form that edits them, and how a
//! save compares it with the properties a type has.

use std::collections::{BTreeSet, HashMap, HashSet};

use laravel::prelude::*;
use laravel::str::{self, Ulid};
use laravel::validation::{Field, InvalidInput, RuleError, Sometimes, ValidationRule, invalid};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::records::{DateUses, Records};
use crate::models::{
    EntityType, Image, ItemType, Link, LinkValue, LinkedItemTypes, NumberFilter, PartialDate, PropertyRules,
    SharedProperty, TypeRuleFields, entity_id, link, web_address,
};

/// What a property holds, which decides the field that will edit it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PropertyKind {
    #[default]
    Text,
    LongText,
    Number,
    Boolean,
    /// A year, a month or a day: see `PartialDate`.
    Date,
    /// A web address, with an optional text to show.
    Url,
    /// Links to entities of a type, by id.
    Entity,
    /// Several images, in an order: see `gallery`.
    Gallery,
    /// Links to other items of the same user: see `ItemLink`. For item types only, since everyone shares the entities.
    Item,
}

impl PropertyKind {
    /// Whether a property of this kind may be in a type's header, in a title or a subtitle. A new kind decides it.
    pub fn fits_header(self) -> bool {
        match self {
            Self::Text | Self::Number | Self::Date | Self::Entity => true,
            Self::LongText | Self::Boolean | Self::Url | Self::Gallery | Self::Item => false,
        }
    }

    /// Whether a property of this kind may be in the sort title of a type. A new kind decides it, and how
    /// `sort_title` compares its values.
    pub(super) fn fits_sort_title(self) -> bool {
        match self {
            Self::Text | Self::Number | Self::Boolean | Self::Date | Self::Entity => true,
            Self::LongText | Self::Url | Self::Gallery | Self::Item => false,
        }
    }

    /// Whether the lists have a filter for a property of this kind, unless its administrator says otherwise. A new kind
    /// decides it.
    pub fn filterable_by_default(self) -> bool {
        match self {
            Self::Text | Self::Number | Self::Boolean | Self::Date | Self::Entity => true,
            Self::LongText | Self::Url | Self::Gallery | Self::Item => false,
        }
    }

    /// Whether the lists can have a filter for a property of this kind at all. A new kind decides it, and what its
    /// filter asks for in `filters`.
    fn fits_filter(self) -> bool {
        self != Self::Item
    }

    /// Whether the lists can be sorted by a property of this kind, once its administrator says so. A new kind decides
    /// it, and how `SortOrder` compares its values.
    pub(super) fn fits_sort(self) -> bool {
        match self {
            Self::Text | Self::Number | Self::Boolean | Self::Date | Self::Entity => true,
            Self::LongText | Self::Url | Self::Gallery | Self::Item => false,
        }
    }

    /// Whether a property of this kind may be in a rule between the properties of its type. A new kind decides it. The
    /// links to items can't, not even as a condition: deleting an item removes those that others have to it, which would
    /// then break a rule without being edited.
    pub(super) fn fits_type_rule(self) -> bool {
        match self {
            Self::Text
            | Self::LongText
            | Self::Number
            | Self::Boolean
            | Self::Date
            | Self::Url
            | Self::Entity
            | Self::Gallery => true,
            Self::Item => false,
        }
    }

    /// Whether a property can associate a value of this kind with each of its entities. A new kind decides it.
    pub(super) fn fits_link_value(self) -> bool {
        match self {
            Self::Text | Self::Number | Self::Boolean | Self::Date | Self::Entity => true,
            Self::LongText | Self::Url | Self::Gallery | Self::Item => false,
        }
    }

    /// The value to store for `value`, not empty, in a property of this kind with these `rules`; the error is a
    /// translation key. A text holds at most 255 characters, a long text has no limit, a number is a whole number,
    /// a yes/no is `true` or `false`, and a date exists, besides what the rules ask; `web_address` checks an address.
    /// With `accepts_format`, a text that isn't in the format of the rules is stored as typed: nothing else can be
    /// accepted. Links to entities depend on their property and on the entities that exist, and the images of a gallery
    /// on who sends them: `actions::values` checks both, and `actions::item_links` the links to items. A new kind
    /// decides its own.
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
            (Self::Date, Value::String(text)) => {
                rules.check_precision(PartialDate::parse(&text).ok_or("errors.date")?)?;
                Ok(text.into())
            }
            (Self::Url, value) => web_address::check(&value),
            (
                Self::Text
                | Self::LongText
                | Self::Number
                | Self::Boolean
                | Self::Date
                | Self::Entity
                | Self::Gallery
                | Self::Item,
                _,
            ) => Err("errors.invalid".into()),
        }
    }
}

/// The most characters of a text value.
pub(super) const TEXT_LENGTH: u32 = 255;

/// A property of a type, whatever the type defines.
pub trait TypeProperty: Sized {
    fn id(&self) -> Ulid;
    fn label(&self) -> &str;
    fn slug(&self) -> &str;
    fn kind(&self) -> PropertyKind;
    fn required(&self) -> bool;
    fn rules(&self) -> Option<&PropertyRules>;

    /// Whether properties like it can link to items.
    fn can_link_to_items() -> bool {
        false
    }

    /// Whether the lists have a filter for it.
    fn filterable(&self) -> bool;

    /// Whether the lists can be sorted by it.
    fn sortable(&self) -> bool;

    /// The type of the entities it links to, if it does.
    fn entity_type(&self) -> Option<Ulid>;

    /// Whether it may link to several entities, or to several items.
    fn multiple(&self) -> bool;

    /// The types of the items it can link to, if it does; only a property of an item type can.
    fn linked_item_types(&self) -> Option<&LinkedItemTypes> {
        None
    }

    /// Whether its links show on both items.
    fn two_way(&self) -> bool {
        false
    }

    /// What the other item calls a two-way link, when it's not by the same label.
    fn other_label(&self) -> Option<&str> {
        None
    }

    /// What it associates with each entity.
    fn link_value(&self) -> Option<&LinkValue>;

    /// The type it belongs to.
    fn owner(&self) -> Ulid;

    /// What has its values: items, or entities.
    fn records() -> &'static Records;

    /// Count the items or the entities that associate a value with an entity of the property, or that have a value for
    /// a gallery, for `lost_values`.
    fn load_lost_values(&mut self) -> impl Future<Output = laravel::Result<()>> + Send;

    /// How many lose such a value, once `load_lost_values` has counted them.
    fn lost_values(&self) -> u64;

    /// Add one to the type `owner`, with the `fields` once checked.
    fn add(
        owner: Ulid,
        id: Ulid,
        fields: PropertyFields,
        position: i32,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Change it to the `fields`, once checked.
    fn change(&mut self, fields: PropertyFields, position: i32) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Delete it.
    fn remove(self) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Whether it links to entities of the type it belongs to, whose titles would then need themselves.
    fn links_to_own_type(&self) -> bool {
        self.entity_type() == Some(self.owner())
    }

    /// Whether it may be in the header of its type.
    fn fits_header(&self) -> bool {
        self.kind().fits_header() && !self.links_to_own_type()
    }

    /// Whether it may be in the sort title of its type: with several entities, its values have no single order.
    fn fits_sort_title(&self) -> bool {
        self.kind().fits_sort_title() && !self.multiple() && !self.links_to_own_type()
    }

    /// The change of `fields` that the saved values prevent, if any: another kind or entity type once the property has
    /// a value, a single value once an item or an entity has several, a precision that one of the saved dates doesn't
    /// have or, once items are linked, whether it's two-way and has another label, and a type of linked items left out.
    /// The rules of `fields` are those of their kind already.
    fn refused_change(&self, fields: &PropertyFields, saved: &PropertyUse) -> Option<RefusedChange> {
        let prevented = |rules: Option<&PropertyRules>| {
            let precision = rules.and_then(|rules| rules.precision);

            precision.is_some_and(|precision| saved.dates.iter().any(|uses| uses.prevents(precision)))
        };
        let leaves_out = |linked: &Ulid| {
            self.linked_item_types().is_some_and(|types| types.has(*linked))
                && !fields
                    .linked_item_types
                    .as_ref()
                    .is_some_and(|types| types.has(*linked))
        };
        if saved.used && fields.kind != self.kind() {
            Some(RefusedChange::Kind)
        } else if saved.used && fields.entity_type_id != self.entity_type() {
            Some(RefusedChange::EntityType)
        } else if saved.used && fields.two_way != self.two_way() {
            Some(RefusedChange::TwoWay)
        } else if saved.used && fields.other_label.is_some() != self.other_label().is_some() {
            Some(RefusedChange::OtherLabel)
        } else if saved.linked_types.iter().any(leaves_out) {
            Some(RefusedChange::LinkedItemTypes)
        } else if saved.several && !fields.multiple {
            Some(RefusedChange::SingleValue)
        } else if prevented(fields.rules.as_ref()) {
            Some(RefusedChange::Precision)
        } else if prevented(fields.link_value.as_ref().and_then(|value| value.rules.as_ref())) {
            Some(RefusedChange::LinkPrecision)
        } else {
            None
        }
    }

    /// Whether the values associated with its entities no longer fit once `link_value` replaces its own.
    fn loses_values(&self, link_value: Option<&LinkValue>) -> bool {
        self.link_value()
            .is_some_and(|current| !current.keeps_values(link_value))
    }

    /// The entities that `value`, of this property, names: those it links to, and those associated with them.
    fn entities_in(&self, value: &Value) -> Vec<Ulid> {
        if self.kind() != PropertyKind::Entity {
            return Vec::new();
        }
        let associates_entities = self
            .link_value()
            .is_some_and(|link_value| link_value.kind == PropertyKind::Entity);

        Link::in_value(value)
            .flat_map(|link| {
                let associated = link.value.as_ref().filter(|_| associates_entities).and_then(entity_id);
                [Some(link.entity), associated]
            })
            .flatten()
            .collect()
    }
}

/// What the items, or the entities, of every user have for a property.
#[derive(Debug, Default)]
pub struct PropertyUse {
    /// Whether one has a value.
    pub used: bool,
    /// Whether one links to several others.
    pub several: bool,
    /// The precisions of their dates.
    pub dates: Vec<DateUses>,
    /// The types of the items that they link to.
    pub linked_types: Vec<Ulid>,
}

/// The same for each property of a type.
#[derive(Default)]
pub struct PropertyUsesOfType {
    values: HashMap<Ulid, u64>,
    several: HashMap<Ulid, u64>,
    dates: HashMap<Ulid, Vec<DateUses>>,
    linked_types: HashMap<Ulid, HashMap<Ulid, u64>>,
}

impl PropertyUsesOfType {
    pub async fn of(records: &Records, of_type: Ulid) -> laravel::Result<Self> {
        Ok(Self {
            values: records.counts_by_property(of_type).await?,
            several: records.counts_with_several(of_type).await?,
            dates: records.date_uses(Some(of_type)).await?,
            linked_types: records.linked_types().await?,
        })
    }

    fn is_used(&self, property: Ulid) -> bool {
        self.values.contains_key(&property)
    }

    pub fn property(&self, id: Ulid) -> PropertyUse {
        PropertyUse {
            used: self.is_used(id),
            several: self.several.contains_key(&id),
            dates: self.dates.get(&id).cloned().unwrap_or_default(),
            linked_types: self
                .linked_types
                .get(&id)
                .into_iter()
                .flat_map(HashMap::keys)
                .copied()
                .collect(),
        }
    }
}

/// What of a property the values of items or entities keep from changing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusedChange {
    Kind,
    EntityType,
    /// Whether the links show on both items.
    TwoWay,
    /// Whether the two sides of a two-way property have different labels.
    OtherLabel,
    /// A type of items that some are linked to.
    LinkedItemTypes,
    SingleValue,
    /// The precision of its dates, or of those it associates with its entities.
    Precision,
    LinkPrecision,
}

impl RefusedChange {
    /// The field of `PropertyFields` that would change.
    pub fn field(self) -> &'static str {
        match self {
            Self::Kind => "kind",
            Self::EntityType => "entity_type_id",
            Self::TwoWay => "two_way",
            Self::OtherLabel => "other_label",
            Self::LinkedItemTypes => "linked_item_types",
            Self::SingleValue => "multiple",
            Self::Precision => "rules.precision",
            Self::LinkPrecision => "link_value.rules.precision",
        }
    }
}

/// A property as headers, sort titles and layouts look it up, by its slug.
pub struct NamedProperty<'a> {
    pub slug: &'a str,
    pub label: &'a str,
    pub kind: PropertyKind,
    pub id: Ulid,
    /// The type of the entities it links to, if it does.
    pub entity_type: Option<Ulid>,
    /// Whether it may link to several entities.
    pub multiple: bool,
    /// See `TypeProperty::links_to_own_type`.
    pub links_to_own_type: bool,
}

/// The properties by slug, to resolve a header, a sort title or a layout.
pub fn named(properties: &[impl TypeProperty]) -> Vec<NamedProperty<'_>> {
    properties
        .iter()
        .map(|property| NamedProperty {
            slug: property.slug(),
            label: property.label(),
            kind: property.kind(),
            id: property.id(),
            entity_type: property.entity_type(),
            multiple: property.multiple(),
            links_to_own_type: property.links_to_own_type(),
        })
        .collect()
}

/// The properties of a new type by slug, with the `ids` they will take, in the same order. None links to it yet.
pub fn named_fields<'a>(fields: &'a [PropertyFields], ids: &[Ulid]) -> Vec<NamedProperty<'a>> {
    fields
        .iter()
        .zip(ids)
        .map(|(field, id)| NamedProperty {
            slug: &field.slug,
            label: &field.label,
            kind: field.kind,
            id: *id,
            entity_type: field.entity_type_id.filter(|_| field.kind == PropertyKind::Entity),
            multiple: field.multiple,
            links_to_own_type: false,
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
    /// Whether it may link to several entities or items, for `PropertyKind::Entity` and `PropertyKind::Item` only.
    #[serde(default)]
    pub multiple: bool,
    /// The types of the items it can link to, for `PropertyKind::Item` only.
    #[validate(invalid = "errors.invalid")]
    pub linked_item_types: Option<LinkedItemTypes>,
    /// Whether its links show on both items, for a shared property that links to items only.
    #[serde(default)]
    #[validate(invalid = "errors.invalid")]
    pub two_way: bool,
    /// What the other item calls a two-way link. Without it, both have the same label.
    #[validate(max_length(255).message("errors.too_long"))]
    pub other_label: Option<String>,
    /// What it associates with each entity, only when it may link to several.
    pub link_value: Option<LinkValue>,
    /// What its values must respect. Those of another kind are ignored.
    pub rules: Option<PropertyRules>,
    /// Whether the lists have a filter for it: `check_rules` fills it in when it's left out.
    #[validate(invalid = "errors.invalid")]
    pub filterable: Sometimes<bool>,
    /// How the filter of a number or a date starts. That of another kind is ignored.
    #[serde(default)]
    #[validate(invalid = "errors.invalid")]
    pub default_filter: NumberFilter,
    /// Whether the lists can be sorted by it: `check_rules` keeps it only for a property that fits.
    #[serde(default)]
    #[validate(invalid = "errors.invalid")]
    pub sortable: bool,
}

/// What the Properties dialog sends: the properties of a type, and what they require of each other.
pub struct SentProperties {
    pub fields: Vec<PropertyFields>,
    /// The rules, whose properties are named by slug; without them, the type keeps its own.
    pub validation: Option<Vec<TypeRuleFields>>,
}

impl From<Vec<PropertyFields>> for SentProperties {
    fn from(fields: Vec<PropertyFields>) -> Self {
        Self {
            fields,
            validation: None,
        }
    }
}

impl PropertyFields {
    /// Whether the property is shared between item types, or about to be.
    pub(super) fn is_shared(&self) -> bool {
        self.share || self.shared_property_id.is_some()
    }

    /// Whether the lists have a filter for it: as its kind usually has when the form doesn't say.
    pub(super) fn is_filterable(&self) -> bool {
        let chosen = self.filterable.present().copied();

        self.kind.fits_filter() && chosen.unwrap_or(self.kind.filterable_by_default())
    }

    /// Take from `shared` what is common to every item type that uses it.
    pub(super) fn copy(&mut self, shared: &SharedProperty) {
        self.label.clone_from(&shared.label);
        self.slug.clone_from(&shared.slug);
        self.kind = shared.kind;
        self.entity_type_id = shared.entity_type_id;
        self.multiple = shared.multiple;
        self.linked_item_types.clone_from(&shared.linked_item_types);
        self.two_way = shared.two_way;
        self.other_label.clone_from(&shared.other_label);
        self.link_value.clone_from(&shared.link_value);
        self.rules.clone_from(&shared.rules);
        self.filterable = Sometimes::Present(shared.filterable);
        self.default_filter = shared.default_filter;
        self.sortable = shared.sortable;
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
        check_item_types(fields, true, path).await?;

        check_rules(fields, path)
    }
}

/// Where the errors of a property are in the list that a type's form sends.
fn path_in_list(index: usize) -> String {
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

/// What a form accepts to delete, `count` at most: the values that as many items or entities associate with the
/// entities of a property, or the images of a gallery.
#[laravel::input]
pub struct AcceptedDeletion {
    property: Ulid,
    count: u64,
}

impl AcceptedDeletion {
    fn covers(accepted: &[Self], property: Ulid, count: u64) -> bool {
        accepted
            .iter()
            .any(|deletion| deletion.property == property && deletion.count >= count)
    }
}

/// What a save of the properties of a type changed besides them.
pub struct SavedProperties {
    /// The order of those it already had.
    pub reordered: bool,
    /// The format of a text, so the titles that show it.
    pub formats: bool,
    /// The header or the sort title of the type, so the titles that they make.
    pub titles: bool,
    /// The images of the galleries deleted, whose files the caller deletes once the transaction commits.
    pub deleted_images: Vec<Image>,
}

/// Make the `existing` properties of the type `owner`, in their order, match `fields`. `ItemType::save_properties` says
/// what the values prevent. The caller then updates the header, the sort title, the layout and the rules, and sets
/// `SavedProperties::titles`.
pub(super) async fn save_all<P: TypeProperty + Send + Sync>(
    owner: Ulid,
    existing: Vec<P>,
    mut fields: Vec<PropertyFields>,
    new_ids: impl IntoIterator<Item = Ulid>,
    delete_values: &[AcceptedDeletion],
    delete_images: &[AcceptedDeletion],
) -> laravel::Result<SavedProperties> {
    check_entity_types(&mut fields, path_in_list).await?;
    if !P::can_link_to_items()
        && let Some(index) = fields.iter().position(|field| field.kind == PropertyKind::Item)
    {
        invalid!(format!("{}.kind", path_in_list(index)) => "errors.invalid");
    }
    check_item_types(&mut fields, false, path_in_list).await?;
    let before: Vec<Ulid> = existing.iter().map(TypeProperty::id).collect();
    let after: Vec<Ulid> = fields.iter().filter_map(|field| field.id).collect();
    let uses = PropertyUsesOfType::of(P::records(), owner).await?;
    let mut changes = PropertyChanges::between(existing, fields, &uses)?;
    changes.check_values(&uses)?;
    changes.delete_link_values(delete_values).await?;
    let deleted_images = changes.delete_galleries(&uses, delete_images).await?;
    let formats = changes.change_formats();

    // One by one rather than in one query, so that the activity log records each deletion...
    for property in changes.removed {
        property.remove().await?;
    }

    let mut new_ids = new_ids.into_iter();
    for (position, (field, property)) in (0..).zip(changes.saved) {
        match property {
            Some(mut property) => property.change(field, position).await?,
            None => P::add(owner, new_ids.next().unwrap_or_else(str::ulid), field, position).await?,
        }
    }

    Ok(SavedProperties {
        reordered: !before.iter().filter(|id| after.contains(id)).eq(&after),
        formats,
        titles: false,
        deleted_images,
    })
}

/// What saving a list of properties does to those a type has.
struct PropertyChanges<P> {
    /// The properties left out of the list, to delete.
    removed: Vec<P>,
    /// The list in its order, each with the property it changes, or none for a new one.
    saved: Vec<(PropertyFields, Option<P>)>,
}

impl<P: TypeProperty + Send + Sync> PropertyChanges<P> {
    /// Compare `fields` with the type's `existing` properties. Two properties can't share a slug, a field can't name
    /// the property of another type, the rules must make sense, and the properties with a value
    /// somewhere, as `uses` says, can't be deleted, but for the galleries, which `delete_galleries` asks about.
    fn between(
        mut existing: Vec<P>,
        mut fields: Vec<PropertyFields>,
        uses: &PropertyUsesOfType,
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
        if removed
            .iter()
            .any(|property| property.kind() != PropertyKind::Gallery && uses.is_used(property.id()))
        {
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

    /// Refuse the changes that the saved values prevent: see [`TypeProperty::refused_change`].
    fn check_values(&self, uses: &PropertyUsesOfType) -> laravel::Result<()> {
        for (index, (field, property)) in self.saved.iter().enumerate() {
            let Some(property) = property else { continue };
            if let Some(refused) = property.refused_change(field, &uses.property(property.id())) {
                let message = match refused {
                    RefusedChange::Kind | RefusedChange::EntityType => "errors.property_in_use",
                    RefusedChange::TwoWay | RefusedChange::OtherLabel => "errors.property_linked",
                    RefusedChange::LinkedItemTypes => "errors.property_links_to_type",
                    RefusedChange::SingleValue => "errors.property_has_several",
                    RefusedChange::Precision | RefusedChange::LinkPrecision => "errors.property_precision",
                };
                invalid!(format!("{}.{}", path_in_list(index), refused.field()) => message);
            }
        }

        Ok(())
    }

    /// Delete the values associated with the entities of each property whose change no longer fits them. When items or
    /// entities have some, it's refused unless `accepted` has at least as many for the property, with their number as
    /// the error on `link_values.<property id>`, so that the page asks before sending it again.
    async fn delete_link_values(&mut self, accepted: &[AcceptedDeletion]) -> laravel::Result<()> {
        let mut losing = Vec::new();
        let mut refused = InvalidInput::new();
        for (field, property) in &mut self.saved {
            let Some(property) = property else { continue };
            if !property.loses_values(field.link_value.as_ref()) {
                continue;
            }
            property.load_lost_values().await?;
            let count = property.lost_values();
            if count > 0 && !AcceptedDeletion::covers(accepted, property.id(), count) {
                refused.add(format!("link_values.{}", property.id()), count.to_string());
            }
            losing.push(&*property);
        }
        if !refused.is_empty() {
            return Err(refused.into());
        }

        // Even without any value, the rows become plain ids, each once.
        for property in losing {
            P::records().delete_link_values(property.owner(), property.id()).await?;
        }

        Ok(())
    }

    /// Take the images of the galleries being deleted, those that `uses` has, out of the items or the entities, of
    /// every user, and return them. When a gallery has more than `accepted` says, it's refused, with their number as
    /// the error on `images.<property id>`, so that the page asks before sending it again.
    async fn delete_galleries(
        &mut self,
        uses: &PropertyUsesOfType,
        accepted: &[AcceptedDeletion],
    ) -> laravel::Result<Vec<Image>> {
        let mut deleted = Vec::new();
        let mut refused = InvalidInput::new();
        for property in self
            .removed
            .iter_mut()
            .filter(|property| property.kind() == PropertyKind::Gallery && uses.is_used(property.id()))
        {
            let images = P::records()
                .gallery_images(property.owner(), Some(property.id()))
                .await?;
            let count = images.len() as u64;
            if !AcceptedDeletion::covers(accepted, property.id(), count) {
                refused.add(format!("images.{}", property.id()), count.to_string());
            }
            // The entry of the property has their number, once they no longer have it.
            property.load_lost_values().await?;
            deleted.extend(images);
        }
        if !refused.is_empty() {
            return Err(refused.into());
        }

        for property in &self.removed {
            if property.kind() == PropertyKind::Gallery {
                P::records().delete_values(property.owner(), property.id()).await?;
            }
        }

        Ok(deleted)
    }

    /// Whether the texts of a property will be shown in another format.
    fn change_formats(&self) -> bool {
        self.saved.iter().any(|(field, property)| {
            property
                .as_ref()
                .is_some_and(|property| changes_format(property.rules(), field.rules.as_ref()))
        })
    }
}

/// Whether texts with the `new` rules are shown in another format than with the `old` ones.
pub fn changes_format(old: Option<&PropertyRules>, new: Option<&PropertyRules>) -> bool {
    let format = |rules: Option<&PropertyRules>| rules.and_then(|rules| rules.format);

    format(old) != format(new)
}

/// Settle whether each property is filterable, and sortable, which one with several entities can't be. Keep only the
/// rules and the default filter that fit the kind of each property, and the rules that fit the value it associates with
/// each entity, and refuse the rules that make no sense.
fn check_rules(fields: &mut [PropertyFields], path: impl Fn(usize) -> String) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    let mut check = |path: String, kind: PropertyKind, rules: &mut Option<PropertyRules>| {
        *rules = rules.take().unwrap_or_default().of_kind(kind);
        for (name, message) in rules.iter().flat_map(|rules| rules.errors(kind)) {
            errors.add(format!("{path}.{name}"), message);
        }
    };

    for (index, field) in fields.iter_mut().enumerate() {
        field.filterable = Sometimes::Present(field.is_filterable());
        if !matches!(field.kind, PropertyKind::Number | PropertyKind::Date) {
            field.default_filter = NumberFilter::default();
        }
        field.sortable &= field.kind.fits_sort() && !field.multiple;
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
/// transaction, and so does a value that is an entity. The others have no type, nor several values unless they link to
/// items, and only a property that takes several entities has a value associated with each. `path` gives where the
/// errors of each are.
async fn check_entity_types(fields: &mut [PropertyFields], path: impl Fn(usize) -> String) -> laravel::Result<()> {
    for field in fields.iter_mut() {
        if field.kind != PropertyKind::Entity {
            field.entity_type_id = None;
            field.multiple &= field.kind == PropertyKind::Item;
        }
        if !field.multiple || field.kind != PropertyKind::Entity {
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

/// Each property that links to items needs one type at least, that exists: the caller holds the item types. Only a
/// shared one can be two-way: it then takes several values, is never required, and can have another label for the other
/// side, which isn't the same as its own. `are_shared` says so of all of them. `path` gives where the errors of each
/// are.
async fn check_item_types(
    fields: &mut [PropertyFields],
    are_shared: bool,
    path: impl Fn(usize) -> String,
) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    let mut named = Vec::new();
    for (index, field) in fields.iter_mut().enumerate() {
        if field.kind != PropertyKind::Item {
            field.linked_item_types = None;
        }
        field.two_way &= field.kind == PropertyKind::Item && (are_shared || field.is_shared());
        if field.two_way {
            field.multiple = true;
            field.required = false;
        }
        field.other_label = field
            .other_label
            .take()
            .filter(|label| field.two_way && !label.trim().is_empty());
        if field.other_label.as_deref().map(str::trim) == Some(field.label.trim()) {
            errors.add(format!("{}.other_label", path(index)), "errors.other_label_same");
        }
        if field.kind != PropertyKind::Item {
            continue;
        }
        match &mut field.linked_item_types {
            Some(LinkedItemTypes::Only(ids)) if !ids.is_empty() => {
                let mut kept = HashSet::new();
                ids.retain(|id| kept.insert(*id));
                named.extend(ids.iter().map(|id| (index, *id)));
            }
            Some(LinkedItemTypes::Every(_)) => {}
            _ => {
                errors.add(format!("{}.linked_item_types", path(index)), "errors.required");
            }
        }
    }

    let ids: HashSet<Ulid> = named.iter().map(|(_, id)| *id).collect();
    let existing: HashSet<Ulid> = if ids.is_empty() {
        ids
    } else {
        let found = ItemType::query().filter(ItemType::id.is_in(ids)).pluck(ItemType::id);
        found.await?.into_iter().collect()
    };
    let refused: BTreeSet<usize> = named
        .iter()
        .filter(|(_, id)| !existing.contains(id))
        .map(|(index, _)| *index)
        .collect();
    for index in refused {
        errors.add(format!("{}.linked_item_types", path(index)), "errors.invalid");
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(())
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
