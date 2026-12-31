//! The types of the items of a space, like books or records. Everything that changes them, or their order, goes through
//! here: each change waits for the previous one.

pub mod fields;
pub mod shared_fields;

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Ulid;
use serde_json::{Value, json};
use tenancy::prelude::*;

use crate::actions::journal;
use crate::actions::spaces::unless_taken;
use crate::models::{FieldKind, Gender, ItemType, Settings, Space, User};
use crate::support::locale::Locale;
use crate::support::locks;

/// What a manager chooses for an item type.
#[derive(Clone, Debug)]
pub struct Choices {
    pub plural_name: String,
    pub singular_name: String,
    pub address: String,
    /// Ignored in a space in English, which doesn't ask for it.
    pub gender: Option<Gender>,
    pub icon: String,
}

/// Why an item type can't be saved or deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The space has no such type, or no longer.
    Gone,
    /// Another type of the space has the address.
    Taken,
}

/// The types of the space in their order, with the number of their fields.
pub async fn all(space: &Space) -> laravel::Result<Vec<ItemType>> {
    space
        .run(async {
            ItemType::query()
                .order_by(ItemType::position)
                .with_count(ItemType::places)
                .get()
                .await
        })
        .await
}

pub async fn find(space: &Space, id: Ulid) -> laravel::Result<Option<ItemType>> {
    space.run(async { ItemType::find(id).await }).await
}

/// Create a type at the end of the list, with a field for the name of its items.
pub async fn create(by: &User, space: &Space, choices: Choices) -> laravel::Result<Result<ItemType, Refused>> {
    let created = locked(space, async {
        let last: Option<i32> = ItemType::query().max(ItemType::position).await?;
        let item_type = create!(ItemType {
            plural_name: choices.plural_name,
            singular_name: choices.singular_name,
            address: choices.address,
            gender: choices.gender.filter(|_| space.language == Locale::Fr),
            icon: choices.icon,
            position: last.unwrap_or_default() + 1
        })
        .await?;
        add_name_field(space, &item_type).await?;

        Ok(item_type)
    })
    .await;
    let Some(item_type) = unless_taken(created)? else {
        return Ok(Err(Refused::Taken));
    };
    let mut details = json!({
        "name": item_type.plural_name,
        "singular_name": item_type.singular_name,
        "type_address": item_type.address,
        "icon": item_type.icon,
    });
    if let Some(gender) = item_type.gender {
        details["gender"] = json!(gender);
    }
    journal::record(space, by, "item_type.created", details).await;

    Ok(Ok(item_type))
}

async fn add_name_field(space: &Space, item_type: &ItemType) -> laravel::Result<()> {
    let (name, address) = match space.language {
        Locale::En => ("Name", "name"),
        Locale::Fr => ("Nom", "nom"),
    };
    let choices = fields::Choices {
        name: name.to_owned(),
        address: address.to_owned(),
        help: None,
        settings: Settings::default(),
    };

    fields::insert(item_type.id, FieldKind::Text, choices, true).await
}

pub async fn change(by: &User, space: &Space, id: Ulid, choices: Choices) -> laravel::Result<Result<(), Refused>> {
    let changed = locked(space, async {
        let Some(mut item_type) = ItemType::find(id).await? else {
            return Ok(None);
        };
        let Choices {
            plural_name,
            singular_name,
            address,
            gender,
            icon,
        } = choices;
        // A space that went from French to English keeps the genders, for the day it goes back...
        let gender = if space.language == Locale::Fr {
            gender
        } else {
            item_type.gender
        };
        let name = item_type.plural_name.clone();
        let details = journal::changes([
            ("name", json!(name), json!(plural_name)),
            ("singular_name", json!(item_type.singular_name), json!(singular_name)),
            ("type_address", json!(item_type.address), json!(address)),
            ("gender", json!(item_type.gender), json!(gender)),
            ("icon", json!(item_type.icon), json!(icon)),
        ]);
        update!(item_type {
            plural_name: plural_name,
            singular_name: singular_name,
            address: address,
            gender: gender,
            icon: icon
        })
        .await?;

        Ok(Some((name, details)))
    })
    .await;
    let Some(changed) = unless_taken(changed)? else {
        return Ok(Err(Refused::Taken));
    };
    let Some((name, mut details)) = changed else {
        return Ok(Err(Refused::Gone));
    };
    if !details.is_empty() {
        // The entry names the type, even when its name stays...
        details.entry("name").or_insert(Value::String(name));
        journal::record(space, by, "item_type.changed", details.into()).await;
    }

    Ok(Ok(()))
}

/// Delete a type, with the fields that belong to it. The shared ones stay.
pub async fn delete(by: &User, space: &Space, id: Ulid) -> laravel::Result<Result<(), Refused>> {
    let deleted = locked(space, async {
        let Some(item_type) = ItemType::find(id).await? else {
            return Ok(None);
        };
        let details = json!({ "name": item_type.plural_name, "type_address": item_type.address });
        item_type.delete().await?;

        Ok(Some(details))
    })
    .await?;
    let Some(details) = deleted else {
        return Ok(Err(Refused::Gone));
    };
    journal::record(space, by, "item_type.deleted", details).await;

    Ok(Ok(()))
}

/// Put the types in the order of these IDs. The list may be out of date: a type that is gone is ignored, and one that
/// the list doesn't have goes last.
pub async fn reorder(space: &Space, ids: &[Ulid]) -> laravel::Result<()> {
    locked(space, async {
        let types = ItemType::query().order_by(ItemType::position).get().await?;

        for (mut item_type, position) in in_order(types, ids, |item_type| item_type.id) {
            if item_type.position != position {
                update!(item_type { position: position }).await?;
            }
        }

        Ok(())
    })
    .await
}

/// The rows with their new positions. Those that the list doesn't have keep their order, after the others.
fn in_order<T>(mut rows: Vec<T>, ids: &[Ulid], id: impl Fn(&T) -> Ulid) -> impl Iterator<Item = (T, i32)> {
    rows.sort_by_key(|row| ids.iter().position(|known| *known == id(row)).unwrap_or(ids.len()));

    rows.into_iter().zip(1..)
}

/// Run `action` in a transaction while nobody else can change the types of the space or their fields, so that two of
/// them never get the same place.
async fn locked<T: Send>(space: &Space, action: impl Future<Output = laravel::Result<T>> + Send) -> laravel::Result<T> {
    // On the heap: with the futures around it, a change of a field is too big for the stack of a thread...
    let action = Box::pin(action);

    space
        .run(async {
            db::transaction(async |_| {
                locks::hold_in_space("item-types").await?;

                action.await
            })
            .await
        })
        .await
}
