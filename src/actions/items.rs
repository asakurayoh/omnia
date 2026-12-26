//! The items of a user's collection. Each write loads the item's type with its properties first: the values are
//! checked against them, its header gives the title, and the activity log names them (see
//! `Item::before_activity_logged`). A save shares the locks on the type, then on the entity types (see `Titles`), then
//! locks the item. What changes several items takes the same locks, each kind in the order of the ids.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use spatie_activitylog::without_logging;

use crate::actions::images::{self, ImageChange, Regeneration};
use crate::actions::values;
use crate::models::{Image, Item, ItemType, PropertyValues, SentValues, StoredTitles, Titles, User, as_stored_now};

/// What an edit of several items does to their property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PropertyAction {
    /// Links to more entities, after those that each item has.
    Add,
    Replace,
    Empty,
}

/// The same change for several items.
pub struct PropertyEdit {
    /// The property of their type or, when they are of several, the shared property that their types use.
    pub property: Ulid,
    pub action: PropertyAction,
    /// The value to add or to replace theirs with, under the id of `property`.
    pub values: SentValues,
}

/// A new item of the type `item_type_id` in the user's collection. Without a file in `image`, it gets a copy of the
/// image of `copy_image_from`, another of the user's items.
pub async fn create(
    user: &User,
    item_type_id: Ulid,
    values: SentValues,
    image: ImageChange,
    copy_image_from: Option<Ulid>,
) -> laravel::Result<Item> {
    db::transaction(async move |_| {
        let Some(item_type) = locked_type(item_type_id).await? else {
            invalid!("item_type_id" => "errors.invalid");
        };
        let titles = Titles::hold().await?;
        // Locked where an edit locks its item, but refused only once the values are right.
        let original = match (&image, copy_image_from) {
            (ImageChange::Keep, Some(id)) => Some(image_to_copy(user, id).await?),
            _ => None,
        };
        let values = values::checked(&item_type.properties, values).await?;
        let StoredTitles { title, sort_title } = titles.of(&item_type, &values).await?;
        let image = original.map_or(Ok(image), ImageChange::copy_of)?;
        let (image, image_event) = images::apply(image, None).await?;

        let mut item = without_logging(async {
            create!(Item {
                user_id: user.id,
                item_type_id: item_type.id,
                values,
                title,
                sort_title,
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

/// The image of an item of the user, under a lock that keeps its files in place until the end of the transaction.
/// Someone else's item is as good as none.
async fn image_to_copy(user: &User, id: Ulid) -> laravel::Result<Option<Image>> {
    let item = Item::query()
        .filter(Item::user_id.eq(user.id))
        .shared_lock()
        .find(id)
        .await?;

    Ok(item.and_then(|item| item.image))
}

/// Replace the item's values, and make `image` to its image; its type never changes.
pub async fn update(item: &mut Item, values: SentValues, image: ImageChange) -> laravel::Result<()> {
    db::transaction(async move |_| {
        ItemType::query().shared_lock().find_or_fail(item.item_type_id).await?;
        let titles = Titles::hold().await?;
        *item = locked(item.id).await?;
        load_type(item).await?;
        let values = values::checked(&item.item_type.properties, values).await?;
        write(item, values, &titles, image).await
    })
    .await
}

/// Give the item `values`, once checked, with the title they make, and make `image` to its image. The caller holds the
/// locks, and has loaded its type.
async fn write(item: &mut Item, values: PropertyValues, titles: &Titles, image: ImageChange) -> laravel::Result<()> {
    let StoredTitles { title, sort_title } = titles.of(&*item.item_type, &values).await?;
    let (image, image_event) = images::apply(image, item.image.clone()).await?;

    let mut old = item.clone();
    old.values = as_stored_now(&item.item_type.properties, &item.values).into();
    without_logging(async {
        update!(item {
            values,
            title,
            sort_title,
            image
        })
        .await
    })
    .await?;
    if item.values == old.values && image_event.is_none() {
        return Ok(());
    }
    record(item, "updated", Some(&old), image_event).await
}

/// Make the same change to one property of several items of the user, or to none of them. Only its value is checked: the
/// others stay as they are, even those that a change of their type no longer accepts. The errors are under
/// `values.<edit.property>`, whichever type refuses it.
pub async fn update_many(user: &User, ids: &BTreeSet<Ulid>, edit: PropertyEdit) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let (titles, items) = lock_many(user, ids).await?;
        let types: BTreeMap<Ulid, &ItemType> = items.iter().map(|item| (item.item_type_id, &*item.item_type)).collect();
        let mut changes = HashMap::new();
        for (id, item_type) in types {
            changes.insert(id, checked_change(&edit, item_type).await?);
        }

        for mut item in items {
            let (property, value) = &changes[&item.item_type_id];
            let current = as_stored_now(&item.item_type.properties, &item.values);
            let mut values = current.clone();
            match (edit.action, value) {
                (PropertyAction::Add, Some(added)) => add_links(&mut values, *property, added),
                (_, Some(value)) => {
                    values.insert(*property, value.clone());
                }
                (_, None) => {
                    values.remove(property);
                }
            }
            if values != current {
                write(&mut item, values, &titles, ImageChange::Keep).await?;
            }
        }

        Ok(())
    })
    .await
}

/// The property of the type that the edit is about, and the value to add or to set, `None` to empty it.
async fn checked_change(edit: &PropertyEdit, item_type: &ItemType) -> laravel::Result<(Ulid, Option<Value>)> {
    let Some(property) = item_type
        .properties
        .iter()
        .find(|property| property.id == edit.property || property.shared_property_id == Some(edit.property))
    else {
        invalid!("property_id" => "errors.property_not_common");
    };
    if edit.action == PropertyAction::Add && !property.multiple {
        invalid!("action" => "errors.invalid");
    }

    // Under the id that the form knows, that of a shared property included.
    let mut asked = property.clone();
    asked.id = edit.property;
    asked.required |= edit.action != PropertyAction::Empty;
    let mut values = values::checked(&[asked], edit.values.clone()).await?;

    Ok((property.id, values.remove(&edit.property)))
}

/// Add the links that the property doesn't have yet, after its own.
fn add_links(values: &mut PropertyValues, property: Ulid, added: &Value) {
    let mut links = values
        .get(&property)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let missing: Vec<Value> = added
        .as_array()
        .into_iter()
        .flatten()
        .filter(|link| !links.contains(link))
        .cloned()
        .collect();
    links.extend(missing);
    values.insert(property, links.into());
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

/// Delete several items of the user, or none of them.
pub async fn delete_many(user: &User, ids: &BTreeSet<Ulid>) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let (_, items) = lock_many(user, ids).await?;
        for item in &items {
            record(item, "deleted", None, None).await?;
        }
        images::delete_after_commit(items.into_iter().filter_map(|item| item.image)).await?;
        Item::owned_among(user, ids).delete().await?;

        Ok(())
    })
    .await
}

/// Lock several items of the user, each with its type and its properties. A deletion takes the locks of a save too:
/// whoever changes a type or an entity writes many items at once, in any order, and the two would block each other.
/// Refuses them all when one is gone, or someone else's, without telling which.
async fn lock_many(user: &User, ids: &BTreeSet<Ulid>) -> laravel::Result<(Titles, Vec<Item>)> {
    // An item never changes type.
    let types: BTreeSet<Ulid> = Item::owned_among(user, ids)
        .pluck(Item::item_type_id)
        .await?
        .into_iter()
        .collect();
    ItemType::query()
        .filter(ItemType::id.is_in(&types))
        .order_by(ItemType::id)
        .shared_lock()
        .get()
        .await?;
    let titles = Titles::hold().await?;
    let items = Item::owned_among(user, ids)
        .with(Item::item_type.with(ItemType::properties_in_order()))
        .lock_for_update()
        .get()
        .await?;
    if items.len() != ids.len() {
        invalid!("ids" => "errors.items_gone");
    }

    Ok((titles, items))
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

/// Log the write with the title of the item, and with the entities it has and those of its `old` values.
async fn record(
    item: &Item,
    event: &str,
    old: Option<&Item>,
    image_event: Option<&'static str>,
) -> laravel::Result<()> {
    let properties = &item.item_type.properties;

    values::record(
        item,
        event,
        old,
        properties,
        |written| &written.values,
        item.title.as_deref(),
        image_event,
    )
    .await
}
