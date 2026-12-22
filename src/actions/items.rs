//! The items of a user's collection. Each write loads the item's type with its properties first: the values are
//! checked against them, and the activity log names them (see `Item::before_activity_logged`).

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use serde_json::{Map, Value, json};
use spatie_activitylog::without_logging;

use crate::actions::activity_log;
use crate::actions::images::{self, ImageChange, Regeneration};
use crate::models::{
    Entity, Item, ItemType, ItemTypeProperty, Link, LinkValue, PropertyKind, PropertyValues, User, ValueError,
    entity_id, is_empty, resolve_values,
};

/// A new item of the type `item_type_id` in the user's collection.
pub async fn create(
    user: &User,
    item_type_id: Ulid,
    fields: HashMap<String, Value>,
    image: ImageChange,
) -> laravel::Result<Item> {
    db::transaction(async move |_| {
        let Some(item_type) = locked_type(item_type_id).await? else {
            invalid!("item_type_id" => "errors.invalid");
        };
        let values = checked_values(&item_type.properties, fields).await?;
        let (image, image_event) = images::apply(image, None).await?;

        let mut item = without_logging(async {
            create!(Item {
                user_id: user.id,
                item_type_id: item_type.id,
                values,
                image,
            })
            .await
        })
        .await?;
        load_type(&mut item).await?;
        record(&item, "created", None, image_event).await?;

        Ok(item)
    })
    .await
}

/// Replace the item's values, and make `image` to its image; its type never changes.
pub async fn update(item: &mut Item, fields: HashMap<String, Value>, image: ImageChange) -> laravel::Result<()> {
    db::transaction(async move |_| {
        ItemType::query().shared_lock().find_or_fail(item.item_type_id).await?;
        *item = locked(item.id).await?;
        load_type(item).await?;
        let values = checked_values(&item.item_type.properties, fields).await?;
        let (image, image_event) = images::apply(image, item.image.clone()).await?;

        let mut old = item.clone();
        old.values = item.values_as_stored_now(&item.item_type.properties).into();
        without_logging(async { update!(item { values, image }).await }).await?;
        if item.values == old.values && image_event.is_none() {
            return Ok(());
        }
        record(item, "updated", Some(&old), image_event).await
    })
    .await
}

pub async fn delete(item: Item) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let mut item = locked(item.id).await?;
        load_type(&mut item).await?;
        record(&item, "deleted", None, None).await?;
        images::delete_after_commit(item.image.clone()).await?;
        without_logging(item.delete()).await
    })
    .await
}

/// Make the reduced images of the item's image again. Reads the image under a lock that keeps an edit or a deletion of
/// the item waiting: it's the one the item has now, and its files stay until they're made.
pub async fn regenerate_image(id: Ulid) -> laravel::Result<Regeneration> {
    db::transaction(async move |_| {
        let item = Item::query().shared_lock().find(id).await?;

        images::regenerate(item.and_then(|item| item.image)).await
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

/// The item as it is, which can't change until the end of the transaction: two edits at once would each replace the
/// same image, and leave the files of one behind.
async fn locked(id: Ulid) -> laravel::Result<Item> {
    Item::query().lock_for_update().find_or_fail(id).await
}

async fn load_type(item: &mut Item) -> laravel::Result<()> {
    item.load(Item::item_type.with(ItemType::properties_in_order())).await
}

/// The values of the form, once checked. The entities they link to can't be deleted until the end of the transaction.
async fn checked_values(
    properties: &[ItemTypeProperty],
    fields: HashMap<String, Value>,
) -> laravel::Result<PropertyValues> {
    let ids: Vec<Ulid> = properties
        .iter()
        .filter_map(|property| Some(property.entities_in(fields.get(&property.id.to_string())?)))
        .flatten()
        .collect();
    let types = Entity::hold(&ids).await?;

    resolve_values(properties, fields, |property, value| match property.kind {
        PropertyKind::Entity => checked_links(property, &value, &types),
        kind => {
            kind.check(&value)?;
            Ok(value)
        }
    })
}

/// The links of the form, as an item stores them, in their order. A property that takes a single entity has one at
/// most. One that takes several has each once, unless it associates a value with them: its rows are then kept as they
/// are, even identical ones. An error in a list of several is under its row. `types` has the type of each entity that
/// exists.
fn checked_links(property: &ItemTypeProperty, value: &Value, types: &HashMap<Ulid, Ulid>) -> Result<Value, ValueError> {
    let rows = value.as_array().ok_or("errors.invalid")?;
    let link_value = property.link_value.as_ref();
    if !property.multiple && rows.len() > 1 {
        return Err("errors.invalid".into());
    }

    let mut linked = HashSet::new();
    let mut stored = Vec::with_capacity(rows.len());
    let mut errors = Vec::new();
    for (position, row) in rows.iter().enumerate() {
        match checked_link(property, row, types) {
            Ok(link) if link_value.is_none() && !linked.insert(link.entity) => {
                errors.push((position, "errors.invalid"));
            }
            Ok(link) => stored.push(link.stored(link_value.is_some())),
            Err(message) => errors.push((position, message)),
        }
    }

    match errors.first() {
        None => Ok(stored.into()),
        Some(_) if property.multiple => Err(ValueError::Rows(errors)),
        Some((_, message)) => Err((*message).into()),
    }
}

/// One link of the form: an entity of the property's type, with a value that fits what the property associates.
fn checked_link(property: &ItemTypeProperty, row: &Value, types: &HashMap<Ulid, Ulid>) -> Result<Link, &'static str> {
    let is_of_type =
        |id: Ulid, entity_type: Option<Ulid>| entity_type.is_some() && types.get(&id).copied() == entity_type;

    let mut link = Link::read(row).ok_or("errors.invalid")?;
    if !is_of_type(link.entity, property.entity_type_id) {
        return Err("errors.invalid");
    }

    link.value = link.value.filter(|value| !is_empty(value));
    match (&property.link_value, &link.value) {
        (None, Some(_)) => Err("errors.invalid"),
        (Some(LinkValue { required: true, .. }), None) => Err("errors.required"),
        (Some(expected), Some(value)) if expected.kind == PropertyKind::Entity => {
            let is_expected = entity_id(value).is_some_and(|id| is_of_type(id, expected.entity_type_id));
            is_expected.then_some(link).ok_or("errors.invalid")
        }
        (Some(expected), Some(value)) => expected.kind.check(value).map(|()| link),
        (_, None) => Ok(link),
    }
}

/// Log the write with the titles that the entities of the item, and of its `old` values, have now, so that the entry
/// still reads once they're renamed or gone, and with what happened to its image.
async fn record(
    item: &Item,
    event: &str,
    old: Option<&Item>,
    image_event: Option<&'static str>,
) -> laravel::Result<()> {
    let ids: Vec<Ulid> = [Some(item), old]
        .into_iter()
        .flatten()
        .flat_map(|item| item.entity_ids(&item.item_type.properties))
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

    let mut properties = images::logged(image_event);
    if !entities.is_empty() {
        properties.insert("entities".into(), entities.into());
    }

    activity_log::record_event(item, event, old, properties).await
}
