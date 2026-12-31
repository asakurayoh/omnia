//! The fields of an item type, in their order. A type always keeps at least one.

use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Ulid;
use serde_json::{Map, Value, json};
use tenancy::prelude::*;

use super::{in_order, locked};
use crate::actions::journal;
use crate::actions::spaces::unless_taken;
use crate::models::{Field, FieldKind, FieldPlace, ItemType, Settings, Space, User};

/// What a manager chooses for a field, besides its kind.
#[derive(Clone, Debug)]
pub struct Choices {
    pub name: String,
    pub address: String,
    pub help: Option<String>,
    /// Ignored for a kind that can't be required.
    pub required: bool,
    /// Those of another kind are ignored.
    pub settings: Settings,
}

impl Choices {
    fn of(place: &FieldPlace) -> Self {
        Self {
            name: place.field.name.clone(),
            address: place.field.address.clone(),
            help: place.field.help.clone(),
            required: place.required,
            settings: place.field.settings.clone(),
        }
    }

    fn for_kind(self, kind: FieldKind) -> Self {
        Self {
            required: self.required && kind.can_be_required(),
            settings: self.settings.of_kind(kind),
            ..self
        }
    }

    /// Each choice, for the journal.
    fn details(&self) -> [(&'static str, Value); 10] {
        let [max_length, format, decimals, minimum, maximum, several] = settings(&self.settings);

        [
            ("name", json!(self.name)),
            ("field_address", json!(self.address)),
            ("help", json!(self.help)),
            ("required", json!(self.required)),
            max_length,
            format,
            decimals,
            minimum,
            maximum,
            several,
        ]
    }
}

/// Why a field can't be saved or deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The space has no such type, or no longer.
    TypeGone,
    /// The type has no such field, or no longer.
    Gone,
    /// Another field of the type has the address.
    Taken,
    /// The type has no other field.
    Last,
}

/// The settings that a field has, as the journal keeps them.
pub fn details(field: &Field) -> Value {
    present(settings(&field.settings)).into()
}

fn settings(settings: &Settings) -> [(&'static str, Value); 6] {
    // The database adds zeros after the point, which would look like a change...
    let limit = |limit: &Option<Decimal>| json!(limit.as_ref().map(Decimal::normalized));
    let Settings {
        max_length,
        format,
        decimals,
        minimum,
        maximum,
        several,
    } = settings;

    [
        ("max_length", json!(max_length)),
        ("format", json!(format)),
        ("decimals", json!(decimals)),
        ("minimum", limit(minimum)),
        ("maximum", limit(maximum)),
        ("several", json!(several)),
    ]
}

fn present<const N: usize>(details: [(&str, Value); N]) -> Map<String, Value> {
    details
        .into_iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// A type and the places of its fields, in their order, or `None` when the space has no such type.
pub async fn all(space: &Space, type_id: Ulid) -> laravel::Result<Option<(ItemType, Vec<FieldPlace>)>> {
    space
        .run(async {
            let Some(item_type) = ItemType::find(type_id).await? else {
                return Ok(None);
            };

            Ok(Some((item_type, places(type_id).await?)))
        })
        .await
}

/// A type and the place of one of its fields.
pub async fn find(space: &Space, type_id: Ulid, id: Ulid) -> laravel::Result<Result<(ItemType, FieldPlace), Refused>> {
    space.run(async { locate(type_id, id).await }).await
}

/// Add a field at the end of the type.
pub async fn add(
    by: &User,
    space: &Space,
    type_id: Ulid,
    kind: FieldKind,
    choices: Choices,
) -> laravel::Result<Result<(), Refused>> {
    let choices = choices.for_kind(kind);
    let mut details = present(choices.details());
    let added = locked(space, async {
        let Some(item_type) = ItemType::find(type_id).await? else {
            return Ok(None);
        };
        insert(type_id, kind, choices).await?;

        Ok(Some(item_type.plural_name))
    })
    .await;
    let Some(added) = unless_taken(added)? else {
        return Ok(Err(Refused::Taken));
    };
    let Some(type_name) = added else {
        return Ok(Err(Refused::TypeGone));
    };
    details.insert("item_type".to_owned(), json!(type_name));
    details.insert("kind".to_owned(), json!(kind));
    journal::record(space, by, "field.created", details.into()).await;

    Ok(Ok(()))
}

/// Write a field and its place, inside `locked`.
pub(super) async fn insert(type_id: Ulid, kind: FieldKind, choices: Choices) -> laravel::Result<()> {
    let last: Option<i32> = FieldPlace::query()
        .filter(FieldPlace::item_type_id.eq(type_id))
        .max(FieldPlace::position)
        .await?;
    let Choices {
        name,
        address,
        help,
        required,
        settings,
    } = choices;
    let field = create!(Field {
        item_type_id: type_id,
        name: name,
        address: address,
        kind: kind,
        help: help,
        settings: settings
    })
    .await?;

    create!(FieldPlace {
        item_type_id: type_id,
        field_id: field.id,
        position: last.unwrap_or_default() + 1,
        required: required
    })
    .await
    .map(drop)
}

/// Change everything but the kind.
pub async fn change(
    by: &User,
    space: &Space,
    type_id: Ulid,
    id: Ulid,
    choices: Choices,
) -> laravel::Result<Result<(), Refused>> {
    let changed = locked(space, async {
        let (item_type, mut place) = match locate(type_id, id).await? {
            Ok(found) => found,
            Err(refused) => return Ok(Err(refused)),
        };
        let mut field = Field::clone(&place.field);
        let choices = choices.for_kind(field.kind);
        let before = Choices::of(&place).details();
        let details = journal::changes(
            before
                .into_iter()
                .zip(choices.details())
                .map(|((name, from), (_, to))| (name, from, to)),
        );
        let name = field.name.clone();
        let Choices {
            name: new_name,
            address,
            help,
            required,
            settings,
        } = choices;
        update!(field {
            name: new_name,
            address: address,
            help: help,
            settings: settings
        })
        .await?;
        update!(place { required: required }).await?;

        Ok(Ok((item_type.plural_name, name, details)))
    })
    .await;
    let Some(changed) = unless_taken(changed)? else {
        return Ok(Err(Refused::Taken));
    };
    let (type_name, name, mut details) = match changed {
        Ok(changed) => changed,
        Err(refused) => return Ok(Err(refused)),
    };
    if !details.is_empty() {
        // The entry names the field and its type, even when they keep their names...
        details.entry("name").or_insert(json!(name));
        details.insert("item_type".to_owned(), json!(type_name));
        journal::record(space, by, "field.changed", details.into()).await;
    }

    Ok(Ok(()))
}

/// Delete a field, unless it is the only one of its type.
pub async fn delete(by: &User, space: &Space, type_id: Ulid, id: Ulid) -> laravel::Result<Result<(), Refused>> {
    let deleted = locked(space, async {
        let (item_type, place) = match locate(type_id, id).await? {
            Ok(found) => found,
            Err(refused) => return Ok(Err(refused)),
        };
        let has_others = FieldPlace::query()
            .filter(FieldPlace::item_type_id.eq(type_id) & FieldPlace::field_id.ne(id))
            .exists()
            .await?;
        if !has_others {
            return Ok(Err(Refused::Last));
        }
        let field = Field::clone(&place.field);
        let details = json!({
            "name": field.name,
            "item_type": item_type.plural_name,
            "field_address": field.address,
        });
        field.delete().await?;

        Ok(Ok(details))
    })
    .await?;
    let details = match deleted {
        Ok(details) => details,
        Err(refused) => return Ok(Err(refused)),
    };
    journal::record(space, by, "field.deleted", details).await;

    Ok(Ok(()))
}

/// Put the fields of a type in the order of these IDs, like `item_types::reorder` for the types.
pub async fn reorder(space: &Space, type_id: Ulid, ids: &[Ulid]) -> laravel::Result<()> {
    locked(space, async {
        for (mut place, position) in in_order(places(type_id).await?, ids, |place| place.field_id) {
            if place.position != position {
                update!(place { position: position }).await?;
            }
        }

        Ok(())
    })
    .await
}

async fn places(type_id: Ulid) -> laravel::Result<Vec<FieldPlace>> {
    FieldPlace::query()
        .filter(FieldPlace::item_type_id.eq(type_id))
        .order_by(FieldPlace::position)
        .with(FieldPlace::field)
        .get()
        .await
}

async fn locate(type_id: Ulid, id: Ulid) -> laravel::Result<Result<(ItemType, FieldPlace), Refused>> {
    let Some(item_type) = ItemType::find(type_id).await? else {
        return Ok(Err(Refused::TypeGone));
    };
    let place = FieldPlace::query()
        .filter(FieldPlace::item_type_id.eq(type_id) & FieldPlace::field_id.eq(id))
        .with(FieldPlace::field)
        .first()
        .await?;

    Ok(place.map(|place| (item_type, place)).ok_or(Refused::Gone))
}
