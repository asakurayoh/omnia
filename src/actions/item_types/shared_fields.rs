//! The fields that several types can use. They belong to the space, and stay even when no type uses them.
//!
//! `fields` does what is the same for any field of a type: changing it there, or taking it away.

use laravel::model::update;
use laravel::str::Ulid;
use serde_json::json;
use tenancy::prelude::*;

use super::fields::{self, Choices, Refused, Rewritten};
use super::locked;
use crate::actions::journal;
use crate::models::{Field, FieldKind, ItemType, Space, User};

/// The shared fields by name. `fields::types_of` gives the types that use each.
pub async fn all(space: &Space) -> laravel::Result<Vec<Field>> {
    space
        .run(async {
            fields::with_types()
                .filter(Field::item_type_id.is_null())
                .order_by(Field::name)
                .order_by(Field::address)
                .order_by(Field::id)
                .get()
                .await
        })
        .await
}

/// A type and the shared fields that it doesn't have, or `None` when the space has no such type.
pub async fn missing_from(space: &Space, type_id: Ulid) -> laravel::Result<Option<(ItemType, Vec<Field>)>> {
    let Some(item_type) = super::find(space, type_id).await? else {
        return Ok(None);
    };
    let mut fields = all(space).await?;
    fields.retain(|field| !is_in(field, type_id));

    Ok(Some((item_type, fields)))
}

pub async fn find(space: &Space, id: Ulid) -> laravel::Result<Option<Field>> {
    space.run(async { locate(id).await }).await
}

/// Create a shared field, which no type uses yet.
pub async fn create(by: &User, space: &Space, kind: FieldKind, choices: Choices) -> laravel::Result<()> {
    let choices = choices.for_kind(kind);
    let details = choices.of_new(kind);
    locked(space, async { fields::write(None, kind, choices).await }).await?;
    journal::record(space, by, "shared_field.created", details.into()).await;

    Ok(())
}

/// Let the other types use a field of a type. It keeps its place there.
pub async fn share(by: &User, space: &Space, type_id: Ulid, id: Ulid) -> laravel::Result<Result<(), Refused>> {
    let shared = locked(space, async {
        let found = match fields::locate(type_id, id).await? {
            Ok(found) => found,
            Err(refused) => return Ok(Err(refused)),
        };
        let mut field = found.field;
        // Another manager just did it...
        if field.is_shared() {
            return Ok(Ok(None));
        }
        let details = json!({
            "name": field.name,
            "item_type": found.item_type.plural_name,
            "field_address": field.address,
        });
        update!(field { item_type_id: None }).await?;

        Ok(Ok(Some(details)))
    })
    .await?;
    match shared {
        Ok(Some(details)) => journal::record(space, by, "shared_field.shared", details).await,
        Ok(None) => {}
        Err(refused) => return Ok(Err(refused)),
    }

    Ok(Ok(()))
}

/// Add a shared field at the end of a type.
pub async fn add(
    by: &User,
    space: &Space,
    type_id: Ulid,
    id: Ulid,
    required: bool,
) -> laravel::Result<Result<(), Refused>> {
    let added = locked(space, async {
        let Some(item_type) = ItemType::find(type_id).await? else {
            return Ok(Err(Refused::TypeGone));
        };
        let Some(field) = locate(id).await? else {
            return Ok(Err(Refused::Gone));
        };
        if is_in(&field, type_id) {
            return Ok(Err(Refused::Already));
        }
        if let Some(taken) = fields::taken(&field.address, &[type_id], None).await? {
            return Ok(Err(taken));
        }
        let required = required && field.kind.can_be_required();
        fields::put_last(type_id, id, required).await?;

        Ok(Ok(json!({
            "name": field.name,
            "item_type": item_type.plural_name,
            "field_address": field.address,
            "required": required,
        })))
    })
    .await?;
    let details = match added {
        Ok(details) => details,
        Err(refused) => return Ok(Err(refused)),
    };
    journal::record(space, by, "shared_field.added", details).await;

    Ok(Ok(()))
}

/// Change everything but the kind, in every type that uses the field. `known` has those that the person was told about.
pub async fn change(
    by: &User,
    space: &Space,
    id: Ulid,
    choices: Choices,
    known: &[Ulid],
) -> laravel::Result<Result<(), Refused>> {
    let changed = locked(space, async {
        match locate(id).await? {
            Some(field) => fields::rewrite(field, choices, known).await,
            None => Ok(Err(Refused::Gone)),
        }
    })
    .await?;
    match changed {
        Ok(rewritten) => record_change(by, space, &rewritten).await,
        Err(refused) => return Ok(Err(refused)),
    }

    Ok(Ok(()))
}

pub(super) async fn record_change(by: &User, space: &Space, rewritten: &Rewritten) {
    let mut details = rewritten.details.clone();
    if details.is_empty() {
        return;
    }
    // The entry names the field, even when it keeps its name...
    details.entry("name").or_insert(json!(rewritten.name));
    details.insert("item_types".to_owned(), json!(rewritten.item_types));
    journal::record(space, by, "shared_field.changed", details.into()).await;
}

/// Delete a shared field from every type that uses it, unless it is the only one of a type. `known` has the types that the
/// person was told about.
pub async fn delete(by: &User, space: &Space, id: Ulid, known: &[Ulid]) -> laravel::Result<Result<(), Refused>> {
    let deleted = locked(space, async {
        let Some(field) = locate(id).await? else {
            return Ok(Err(Refused::Gone));
        };
        if let Some(also_in) = fields::also_in(&field, known) {
            return Ok(Err(also_in));
        }
        if let Some(last) = fields::last_of(&field, None) {
            return Ok(Err(last));
        }
        let details = json!({
            "name": field.name,
            "field_address": field.address,
            "item_types": fields::names(&fields::types_of(&field)),
        });
        field.delete().await?;

        Ok(Ok(details))
    })
    .await?;
    let details = match deleted {
        Ok(details) => details,
        Err(refused) => return Ok(Err(refused)),
    };
    journal::record(space, by, "shared_field.deleted", details).await;

    Ok(Ok(()))
}

fn is_in(field: &Field, type_id: Ulid) -> bool {
    field.places.iter().any(|place| place.item_type_id == type_id)
}

/// A field that belongs to a type isn't found.
async fn locate(id: Ulid) -> laravel::Result<Option<Field>> {
    fields::with_types()
        .filter(Field::item_type_id.is_null())
        .find(id)
        .await
}
