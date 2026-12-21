//! The items of a user's collection. Each write loads the item's type with its properties first: the values are
//! checked against them, and the activity log names them (see `Item::before_activity_logged`).

use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use serde_json::Value;
use spatie_activitylog::{ActivityLog, without_logging};

use crate::models::{Item, ItemType, User, resolve_values};

/// A new item of the type `item_type_id` in the user's collection.
pub async fn create(user: &User, item_type_id: Ulid, fields: HashMap<String, Value>) -> laravel::Result<Item> {
    let Some(item_type) = ItemType::query()
        .with(ItemType::properties_in_order())
        .find(item_type_id)
        .await?
    else {
        invalid!("item_type_id" => "errors.invalid");
    };
    let values = resolve_values(&item_type.properties, fields)?;

    db::transaction(async move |_| {
        // The created item comes back without its type, which the entry names: it's logged once loaded.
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
        ActivityLog::default().record_event(&item, "created", None).await?;

        Ok(item)
    })
    .await
}

/// Replace the item's values; its type never changes.
pub async fn update(item: &mut Item, fields: HashMap<String, Value>) -> laravel::Result<()> {
    load_type(item).await?;
    let values = resolve_values(&item.item_type.properties, fields)?;
    update!(item { values }).await?;

    Ok(())
}

pub async fn delete(mut item: Item) -> laravel::Result<()> {
    load_type(&mut item).await?;
    item.delete().await
}

async fn load_type(item: &mut Item) -> laravel::Result<()> {
    item.load(Item::item_type.with(ItemType::properties_in_order())).await
}
