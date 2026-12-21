use std::collections::{HashMap, HashSet};

use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, IntoEager, create, factory, model, update};
use laravel::prelude::*;
use laravel::str::{self, Ulid};
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::{
    EntityType, Header, Item, ItemTypeLayout, ItemTypeProperty, LogName, PropertyChanges, PropertyFields, PropertyKind,
    User, permissions,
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
        Self::query()
            .with(Self::properties_in_order())
            .order_by(Self::position)
            .order_by(Self::id)
            .get()
            .await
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

    /// The names of the item types with a property that links to each entity type, by entity type id, in the
    /// administrator's order.
    pub async fn names_by_entity_type() -> laravel::Result<HashMap<Ulid, Vec<String>>> {
        let mut names: HashMap<Ulid, Vec<String>> = HashMap::new();
        for item_type in Self::ordered().await? {
            let linked: HashSet<Ulid> = item_type
                .properties
                .iter()
                .filter_map(|property| property.entity_type_id)
                .collect();
            for entity_type in linked {
                names.entry(entity_type).or_default().push(item_type.plural.clone());
            }
        }

        Ok(names)
    }

    /// Make the type's properties match `fields`, in their order: a field with an `id` updates that property, one
    /// without adds a property, and properties left out are deleted. A property that an item has a value for can't be
    /// deleted, nor change kind or entity type, and one that links an item to several entities keeps allowing it. The
    /// header drops the properties deleted or no longer fit for it, unless that leaves a template without a title, and
    /// the layout drops the properties deleted; a new property is in no area. Run it in a transaction, as
    /// `actions::item_types` does: a field that fails returns the validation error after earlier fields were written.
    /// New properties take their ids from `new_ids`, in their order, then fresh ones.
    pub async fn save_properties(
        &mut self,
        mut fields: Vec<PropertyFields>,
        new_ids: impl IntoIterator<Item = Ulid>,
    ) -> laravel::Result<()> {
        check_entity_types(&mut fields).await?;
        let used = Item::counts_by_property(Some(self.id)).await?.into_keys().collect();
        let changes = PropertyChanges::between(self.properties().get().await?, fields, &used)?;
        self.check_links(&changes, &used).await?;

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

    /// One update for the header and the layout, so that a save that changes both is one entry of the activity log.
    async fn forget_properties_gone(&mut self) -> laravel::Result<()> {
        let properties = self.properties().get().await?;

        let mut header = self.header.clone();
        let header_changed = header.keep_only(&properties)?;
        let layout = self.layout.clone().and_then(|layout| layout.keeping(&properties));
        if header_changed || layout != self.layout {
            update!(self { header, layout }).await?;
        }

        Ok(())
    }
}

/// Each property that links to entities needs a type that exists, which can't be deleted until the end of the
/// transaction. The others have neither a type nor several values.
async fn check_entity_types(fields: &mut [PropertyFields]) -> laravel::Result<()> {
    let ids: Vec<Ulid> = fields.iter().filter_map(|field| field.entity_type_id).collect();
    let existing: HashSet<Ulid> = EntityType::query()
        .filter(EntityType::id.is_in(&ids))
        .order_by(EntityType::id)
        .shared_lock()
        .get()
        .await?
        .into_iter()
        .map(|entity_type| entity_type.id)
        .collect();

    for (index, field) in fields.iter_mut().enumerate() {
        if field.kind != PropertyKind::Entity {
            field.entity_type_id = None;
            field.multiple = false;
            continue;
        }
        match field.entity_type_id {
            None => invalid!(format!("properties.{index}.entity_type_id") => "errors.required"),
            Some(id) if !existing.contains(&id) => {
                invalid!(format!("properties.{index}.entity_type_id") => "errors.invalid")
            }
            Some(_) => {}
        }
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
