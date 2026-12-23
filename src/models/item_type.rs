use std::collections::{HashMap, HashSet};

use laravel::auth::policy;
use laravel::db::Builder;
use laravel::model::{Faker, HasMany, IntoCreate, IntoEager, create, factory, model, update};
use laravel::prelude::*;
use laravel::str::{self, Ulid};
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, invalid};
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::link;
use crate::models::{
    EntityField, EntityType, FieldChoices, Header, Item, ItemTypeLayout, ItemTypeProperty, LogName, PropertyChanges,
    PropertyFields, PropertyKind, User, named, permissions,
};

/// The grammatical gender of a type's name, so French text can say « Nouvelle figurine » or « Nouveau livre ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Masculine,
    Feminine,
}

/// A kind of item, like books, DVDs, vinyls or figurines, defined by an administrator with its own properties.
#[model]
pub struct ItemType {
    pub id: Ulid,
    pub singular: String,
    pub plural: String,
    pub gender: Gender,
    pub slug: String,
    pub position: i32,
    pub header: Header,
    pub layout: Option<ItemTypeLayout>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub properties: HasMany<ItemTypeProperty>,
    #[has_many]
    pub items: HasMany<Item>,
}

impl ItemType {
    /// Every item type in the administrator's order, with its properties in theirs.
    pub async fn ordered() -> laravel::Result<Vec<Self>> {
        Self::in_order().with(Self::properties_in_order()).get().await
    }

    /// Every item type in the administrator's order.
    pub fn in_order() -> Builder<Self> {
        Self::query().order_by(Self::position).order_by(Self::id)
    }

    /// The type's properties in their order, to load with it.
    pub fn properties_in_order() -> impl IntoEager<Self> {
        Self::properties.query(|properties| properties.order_by(ItemTypeProperty::position))
    }

    /// The position after the last type, where a new one goes.
    pub async fn next_position() -> laravel::Result<i32> {
        let last: Option<i32> = Self::query().max(Self::position).await?;

        Ok(last.map_or(0, |last| last + 1))
    }

    /// Put the types in the order of `ids`. Types left out keep their position.
    pub async fn reorder(ids: &[Ulid]) -> laravel::Result<()> {
        for (position, id) in (0..).zip(ids) {
            update!(Self::query().filter(Self::id.eq(*id)) { position }).await?;
        }

        Ok(())
    }

    /// The names of the `item_types` with a property that links to each entity type, or associates its entities with
    /// others, by entity type id, in their order.
    pub fn names_by_entity_type(item_types: &[Self]) -> HashMap<Ulid, Vec<String>> {
        names_by(item_types, |item_type| {
            item_type
                .properties
                .iter()
                .flat_map(|property| link::entity_types(property.entity_type_id, property.link_value.as_ref()))
                .collect()
        })
    }

    /// The names of the `item_types` that show each property of the entity types, in their header or on their cards, by
    /// property id, in their order.
    pub fn names_by_entity_field(item_types: &[Self]) -> HashMap<Ulid, Vec<String>> {
        names_by(item_types, |item_type| {
            item_type.entity_fields().map(|field| field.property).collect()
        })
    }

    /// The fields that its header and its cards show of the entities it links to; one may be there several times.
    pub fn entity_fields(&self) -> impl Iterator<Item = &EntityField> {
        self.header
            .fields()
            .chain(self.layout.iter().flat_map(ItemTypeLayout::entity_fields))
    }

    /// The item types with a property that links to `entity_type`, which can't change until the end of the transaction.
    pub async fn hold_linking_to(entity_type: Ulid) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Ulid> = ItemTypeProperty::query()
            .filter(ItemTypeProperty::entity_type_id.eq(entity_type))
            .pluck(ItemTypeProperty::item_type_id)
            .await?;

        Self::query()
            .filter(Self::id.is_in(&ids))
            .order_by(Self::id)
            .lock_for_update()
            .get()
            .await
    }

    /// Make the type's properties match `fields`, in their order: a field with an `id` updates that property, one
    /// without adds a property, and properties left out are deleted. A property that an item has a value for can't be
    /// deleted, nor change kind or entity type, and one that links an item to several entities keeps allowing it. The
    /// header drops the properties deleted or no longer fit for it, unless that leaves a template without a title, and
    /// the fields of a property that links to another entity type, or to none; the layout drops these fields too, and
    /// the properties deleted; a new property is in no area. Run it in a transaction, as `actions::item_types` does: a
    /// field that fails returns the validation error after earlier fields were written. New properties take their ids
    /// from `new_ids`, in their order, then fresh ones. A change that no longer fits the values associated with the
    /// entities of a property deletes them, once `delete_values` has the property's id.
    pub async fn save_properties(
        &mut self,
        mut fields: Vec<PropertyFields>,
        new_ids: impl IntoIterator<Item = Ulid>,
        delete_values: &[Ulid],
    ) -> laravel::Result<()> {
        check_entity_types(&mut fields).await?;
        let used = Item::counts_by_property(Some(self.id)).await?.into_keys().collect();
        let mut changes = PropertyChanges::between(self.properties().get().await?, fields, &used)?;
        self.check_links(&changes, &used).await?;
        delete_link_values(&mut changes, delete_values).await?;

        // One by one rather than in one query, so that the activity log records each deletion...
        for property in changes.removed {
            property.delete().await?;
        }

        let mut new_ids = new_ids.into_iter();
        for (position, (field, property)) in (0..).zip(changes.saved) {
            match property {
                Some(mut property) => {
                    update!(property {
                        label: field.label,
                        slug: field.slug,
                        kind: field.kind,
                        required: field.required,
                        entity_type_id: field.entity_type_id,
                        multiple: field.multiple,
                        link_value: field.link_value,
                        rules: field.rules,
                        position,
                    })
                    .await?;
                }
                None => {
                    create!(self.properties() {
                        id: new_ids.next().unwrap_or_else(str::ulid),
                        label: field.label,
                        slug: field.slug,
                        kind: field.kind,
                        required: field.required,
                        entity_type_id: field.entity_type_id,
                        multiple: field.multiple,
                        link_value: field.link_value,
                        rules: field.rules,
                        position,
                    })
                    .await?;
                }
            }
        }

        self.forget_properties_gone().await
    }

    /// Refuse the changes that would break the links items have: another entity type for a property in `used`, or a
    /// single value for one that links an item to several entities.
    async fn check_links(
        &self,
        changes: &PropertyChanges<ItemTypeProperty>,
        used: &HashSet<Ulid>,
    ) -> laravel::Result<()> {
        let with_several = Item::counts_with_several(Some(self.id)).await?;
        for (index, (field, property)) in changes.saved.iter().enumerate() {
            let Some(property) = property else { continue };
            if field.entity_type_id != property.entity_type_id && used.contains(&property.id) {
                invalid!(format!("properties.{index}.entity_type_id") => "errors.property_in_use");
            }
            if !field.multiple && with_several.contains_key(&property.id) {
                invalid!(format!("properties.{index}.multiple") => "errors.property_has_several");
            }
        }

        Ok(())
    }

    /// Take out of the header and the layout what no longer fits the type's properties, or those of the entity types
    /// they link to. One update for both, so that a save that changes both is one entry of the activity log.
    pub async fn forget_properties_gone(&mut self) -> laravel::Result<()> {
        let properties = self.properties().get().await?;
        let choices = FieldChoices::linked_by(&named(&properties)).await?;

        let mut header = self.header.clone();
        let header_changed = header.keep_only(&properties, &choices)?;
        let layout = self
            .layout
            .clone()
            .and_then(|layout| layout.keeping(&properties, &choices));
        if header_changed || layout != self.layout {
            update!(self { header, layout }).await?;
        }

        Ok(())
    }
}

/// The names of the `item_types` by each of the ids that `ids_of` gives for them, in their order.
fn names_by(item_types: &[ItemType], ids_of: impl Fn(&ItemType) -> HashSet<Ulid>) -> HashMap<Ulid, Vec<String>> {
    let mut names: HashMap<Ulid, Vec<String>> = HashMap::new();
    for item_type in item_types {
        for id in ids_of(item_type) {
            names.entry(id).or_default().push(item_type.plural.clone());
        }
    }

    names
}

/// Delete the values associated with the entities of each property whose change no longer fits them. When items have
/// some, it's refused unless `accepted` has the property's id, with the number of items as the error on
/// `link_values.<property id>`, so that the page asks before sending it again.
async fn delete_link_values(changes: &mut PropertyChanges<ItemTypeProperty>, accepted: &[Ulid]) -> laravel::Result<()> {
    let mut losing = Vec::new();
    for (field, property) in &mut changes.saved {
        let Some(property) = property else { continue };
        if let Some(link_value) = &property.link_value
            && !link_value.keeps_values(field.link_value.as_ref())
        {
            losing.push(property);
        }
    }

    let mut refused = InvalidInput::new();
    for property in &mut losing {
        let has_values = Item::has_link_values(property.id);
        property
            .load_count(ItemTypeProperty::items.query(|items| items.filter(has_values)))
            .await?;
        let items = property.items.count();
        if items > 0 && !accepted.contains(&property.id) {
            refused.add(format!("link_values.{}", property.id), items.to_string());
        }
    }
    if !refused.is_empty() {
        return Err(refused.into());
    }

    // Even without any value, the rows of the items become plain ids, each once.
    for property in losing {
        Item::delete_link_values(property).await?;
    }

    Ok(())
}

/// Each property that links to entities needs a type that exists, which can't be deleted until the end of the
/// transaction, and so does a value that is an entity. The others have neither a type nor several values, and only a
/// property that takes several has a value associated with each.
async fn check_entity_types(fields: &mut [PropertyFields]) -> laravel::Result<()> {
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
        if let Err(message) = check_type(field.kind, field.entity_type_id) {
            errors.add(format!("properties.{index}.entity_type_id"), message);
        }
        let Some(value) = &field.link_value else { continue };
        if let Err(message) = value.check_label() {
            errors.add(format!("properties.{index}.link_value.label"), message);
        }
        if value.kind == PropertyKind::LongText {
            errors.add(format!("properties.{index}.link_value.kind"), "errors.invalid");
        }
        if let Err(message) = check_type(value.kind, value.entity_type_id) {
            errors.add(format!("properties.{index}.link_value.entity_type_id"), message);
        }
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(())
}

#[factory(ItemType)]
pub struct ItemTypeFactory;

impl ItemTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ItemType> {
        let singular = fake.word();
        create!(ItemType {
            plural: format!("{singular}s"),
            singular,
            gender: Gender::Masculine,
            slug: fake.unique().slug(),
            position: 0,
            header: Header::default(),
        })
    }
}

impl ActivityModel for ItemType {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::ItemTypes
            .options()
            .log_only(["singular", "plural", "gender", "slug", "header", "layout"])
    }

    // The log shows the name the type had then, even once it's renamed or deleted, and the number of items deleted
    // with it, which `actions::item_types::delete` counts. Reading a count that wasn't loaded panics, but a loaded one
    // serializes as `items_count`.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        activity.properties.insert("name".into(), self.plural.clone().into());
        if let Some(items) = serde_json::to_value(self)?.get("items_count") {
            activity.properties.insert("items".into(), items.clone());
        }

        Ok(())
    }
}

/// Only users allowed to manage item types define them.
pub struct ItemTypePolicy;

#[policy]
impl ItemTypePolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.has_permission_to(permissions::MANAGE_ITEM_TYPES).await
    }
}
