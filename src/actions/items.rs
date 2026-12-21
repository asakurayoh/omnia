//! The items of a user's collection. Each write loads the item's type with its properties first: the values are
//! checked against them, and the activity log names them (see `Item::before_activity_logged`).

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use serde_json::{Map, Value, json};
use spatie_activitylog::{ActivityLog, ActivityModel, ModelSnapshot, without_logging};

use crate::models::{
    Entity, Item, ItemType, ItemTypeProperty, PropertyKind, PropertyValues, User, linked_ids, resolve_values,
};

/// A new item of the type `item_type_id` in the user's collection.
pub async fn create(user: &User, item_type_id: Ulid, fields: HashMap<String, Value>) -> laravel::Result<Item> {
    db::transaction(async move |_| {
        let Some(item_type) = locked_type(item_type_id).await? else {
            invalid!("item_type_id" => "errors.invalid");
        };
        let values = checked_values(&item_type.properties, fields).await?;

        let mut item = without_logging(async {
            create!(Item {
                user_id: user.id,
                item_type_id: item_type.id,
                values,
            })
            .await
        })
        .await?;
        load_type(&mut item).await?;
        record(&item, "created", None).await?;

        Ok(item)
    })
    .await
}

/// Replace the item's values; its type never changes.
pub async fn update(item: &mut Item, fields: HashMap<String, Value>) -> laravel::Result<()> {
    db::transaction(async move |_| {
        ItemType::query().shared_lock().find_or_fail(item.item_type_id).await?;
        load_type(item).await?;
        let values = checked_values(&item.item_type.properties, fields).await?;

        let old = item.clone();
        without_logging(async { update!(item { values }).await }).await?;
        record(item, "updated", Some(&old)).await
    })
    .await
}

pub async fn delete(mut item: Item) -> laravel::Result<()> {
    db::transaction(async move |_| {
        load_type(&mut item).await?;
        record(&item, "deleted", None).await?;
        without_logging(item.delete()).await
    })
    .await
}

/// The type with its properties, which can't change until the end of the transaction, since `replace_properties` locks
/// the type: the values are checked against them.
async fn locked_type(id: Ulid) -> laravel::Result<Option<ItemType>> {
    ItemType::query()
        .with(ItemType::properties_in_order())
        .shared_lock()
        .find(id)
        .await
}

async fn load_type(item: &mut Item) -> laravel::Result<()> {
    item.load(Item::item_type.with(ItemType::properties_in_order())).await
}

/// The values of the form, once checked. The entities they link to can't be deleted until the end of the transaction.
async fn checked_values(
    properties: &[ItemTypeProperty],
    fields: HashMap<String, Value>,
) -> laravel::Result<PropertyValues> {
    let ids: Vec<Ulid> = fields.values().filter_map(linked_ids).flatten().collect();
    let types = Entity::hold(&ids).await?;

    resolve_values(properties, fields, |property, value| match property.kind {
        PropertyKind::Entity => check_links(property, value, &types),
        kind => kind.check(value),
    })
}

/// A property links to entities of its own type, each once, and to a single one unless it takes several. `types` has the
/// type of each entity that exists.
fn check_links(property: &ItemTypeProperty, value: &Value, types: &HashMap<Ulid, Ulid>) -> Result<(), &'static str> {
    let ids = linked_ids(value).ok_or("errors.invalid")?;
    let are_of_type = ids.iter().all(|id| {
        types
            .get(id)
            .is_some_and(|entity_type| Some(*entity_type) == property.entity_type_id)
    });
    let are_distinct = ids.iter().collect::<HashSet<_>>().len() == ids.len();

    if are_of_type && are_distinct && (property.multiple || ids.len() <= 1) {
        Ok(())
    } else {
        Err("errors.invalid")
    }
}

/// Log the write with the titles that the entities of the item, and of its `old` values, have now, so that the entry
/// still reads once they're renamed or gone.
async fn record(item: &Item, event: &str, old: Option<&Item>) -> laravel::Result<()> {
    let ids: Vec<Ulid> = [Some(item), old]
        .into_iter()
        .flatten()
        .flat_map(Item::entity_ids)
        .collect();
    let entities: Map<String, Value> = Entity::query()
        .with(Entity::entity_type)
        .filter(Entity::id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|entity| {
            let name = json!({ "title": entity.title, "singular": entity.entity_type.singular });
            (entity.id.to_string(), name)
        })
        .collect();

    let logger = ActivityLog::default();
    if !entities.is_empty() {
        logger.before_logging(move |activity| {
            activity.properties.insert("entities".into(), entities.clone().into());
            Ok(())
        });
    }
    let old: Option<ModelSnapshot> = old.map(ActivityModel::activity_snapshot).transpose()?;
    logger.record_event(item, event, old.as_ref()).await?;

    Ok(())
}
