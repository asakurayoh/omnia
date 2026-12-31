//! The fields of an item type, in their order. A type always keeps at least one.
//!
//! What is specific to the shared ones is in `shared_fields`.

use laravel::db::Builder;
use laravel::model::{Relation, create, update};
use laravel::numeric::Decimal;
use laravel::str::Ulid;
use serde_json::{Map, Value, json};
use tenancy::prelude::*;

use super::{in_order, locked, shared_fields};
use crate::actions::journal;
use crate::models::{Field, FieldKind, FieldPlace, ItemType, Settings, Space, User};

/// What a manager chooses for a field, besides its kind and whether a type requires it.
#[derive(Clone, Debug)]
pub struct Choices {
    pub name: String,
    pub address: String,
    pub help: Option<String>,
    /// Those of another kind are ignored.
    pub settings: Settings,
}

impl Choices {
    fn of(field: &Field) -> Self {
        Self {
            name: field.name.clone(),
            address: field.address.clone(),
            help: field.help.clone(),
            settings: field.settings.clone(),
        }
    }

    pub(super) fn for_kind(self, kind: FieldKind) -> Self {
        Self {
            settings: self.settings.of_kind(kind),
            ..self
        }
    }

    /// Each choice, for the journal.
    fn details(&self) -> [(&'static str, Value); 9] {
        let [max_length, format, decimals, minimum, maximum, several] = settings(&self.settings);

        [
            ("name", json!(self.name)),
            ("field_address", json!(self.address)),
            ("help", json!(self.help)),
            max_length,
            format,
            decimals,
            minimum,
            maximum,
            several,
        ]
    }

    /// The details of a new field, for the journal.
    pub(super) fn of_new(&self, kind: FieldKind) -> Map<String, Value> {
        let mut details = present(self.details());
        details.insert("kind".to_owned(), json!(kind));

        details
    }
}

/// Why a field can't be saved or deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The space has no such type, or no longer.
    TypeGone,
    /// There is no such field, or no longer.
    Gone,
    /// The type has no such shared field, or no longer. Others may still use it.
    NotHere,
    /// These types use the field too, but the person who asked didn't know.
    AlsoIn(Vec<String>),
    /// Another field has the address, in a type that uses this one.
    Taken { item_type: String, field: String },
    /// These types have no other field.
    Last(Vec<String>),
    /// The type has the shared field already.
    Already,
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

/// A type, and one of its fields with its place there.
pub struct Found {
    pub item_type: ItemType,
    pub place: FieldPlace,
    pub field: Field,
}

pub async fn find(space: &Space, type_id: Ulid, id: Ulid) -> laravel::Result<Result<Found, Refused>> {
    space.run(async { locate(type_id, id).await }).await
}

/// The types that use a field, in their order. Load the field with `with_types`.
pub fn types_of(field: &Field) -> Vec<&ItemType> {
    let mut types: Vec<&ItemType> = field.places.iter().map(|place| &*place.item_type).collect();
    types.sort_by_key(|item_type| item_type.position);

    types
}

/// Add a field at the end of the type.
pub async fn add(
    by: &User,
    space: &Space,
    type_id: Ulid,
    kind: FieldKind,
    choices: Choices,
    required: bool,
) -> laravel::Result<Result<(), Refused>> {
    let choices = choices.for_kind(kind);
    let required = required && kind.can_be_required();
    let mut details = choices.of_new(kind);
    let added = locked(space, async {
        let Some(item_type) = ItemType::find(type_id).await? else {
            return Ok(Err(Refused::TypeGone));
        };
        if let Some(taken) = taken(&choices.address, &[type_id], None).await? {
            return Ok(Err(taken));
        }
        insert(type_id, kind, choices, required).await?;

        Ok(Ok(item_type.plural_name))
    })
    .await?;
    let type_name = match added {
        Ok(type_name) => type_name,
        Err(refused) => return Ok(Err(refused)),
    };
    details.insert("item_type".to_owned(), json!(type_name));
    details.insert("required".to_owned(), json!(required));
    journal::record(space, by, "field.created", details.into()).await;

    Ok(Ok(()))
}

/// Write a field and its place, inside `locked`.
pub(super) async fn insert(type_id: Ulid, kind: FieldKind, choices: Choices, required: bool) -> laravel::Result<()> {
    let field = write(Some(type_id), kind, choices).await?;

    put_last(type_id, field.id, required).await
}

/// Write a field without its place, inside `locked`.
pub(super) async fn write(type_id: Option<Ulid>, kind: FieldKind, choices: Choices) -> laravel::Result<Field> {
    let Choices {
        name,
        address,
        help,
        settings,
    } = choices;

    create!(Field {
        item_type_id: type_id,
        name: name,
        address: address,
        kind: kind,
        help: help,
        settings: settings
    })
    .await
}

/// Put a field at the end of a type, inside `locked`.
pub(super) async fn put_last(type_id: Ulid, id: Ulid, required: bool) -> laravel::Result<()> {
    let last: Option<i32> = FieldPlace::query()
        .filter(FieldPlace::item_type_id.eq(type_id))
        .max(FieldPlace::position)
        .await?;

    create!(FieldPlace {
        item_type_id: type_id,
        field_id: id,
        position: last.unwrap_or_default() + 1,
        required: required
    })
    .await
    .map(drop)
}

/// Change everything but the kind. All of it but `required` changes in every type that uses the field: `known` has those
/// that the person was told about, besides this one.
pub async fn change(
    by: &User,
    space: &Space,
    type_id: Ulid,
    id: Ulid,
    choices: Choices,
    required: bool,
    known: &[Ulid],
) -> laravel::Result<Result<(), Refused>> {
    let changed = locked(space, async {
        let Found {
            item_type,
            mut place,
            field,
        } = match locate(type_id, id).await? {
            Ok(found) => found,
            Err(refused) => return Ok(Err(refused)),
        };
        let required = required && field.kind.can_be_required();
        let is_shared = field.is_shared();
        let rewritten = match rewrite(field, choices, &[known, &[type_id]].concat()).await? {
            Ok(rewritten) => rewritten,
            Err(refused) => return Ok(Err(refused)),
        };
        let place_details = journal::changes([("required", json!(place.required), json!(required))]);
        update!(place { required: required }).await?;

        Ok(Ok((item_type.plural_name, is_shared, rewritten, place_details)))
    })
    .await?;
    let (type_name, is_shared, mut rewritten, mut details) = match changed {
        Ok(changed) => changed,
        Err(refused) => return Ok(Err(refused)),
    };
    if is_shared {
        shared_fields::record_change(by, space, &rewritten).await;
    } else {
        details.append(&mut rewritten.details);
    }
    if !details.is_empty() {
        // The entry names the field and its type, even when they keep their names...
        details.entry("name").or_insert(json!(rewritten.name));
        details.insert("item_type".to_owned(), json!(type_name));
        journal::record(space, by, "field.changed", details.into()).await;
    }

    Ok(Ok(()))
}

/// What `rewrite` did, for the journal.
pub(super) struct Rewritten {
    pub name: String,
    /// The types that use the field.
    pub item_types: Vec<String>,
    /// What differs.
    pub details: Map<String, Value>,
}

/// Change a field in every type that uses it, inside `locked`, if they are all `known`. Load it with `with_types`.
pub(super) async fn rewrite(
    mut field: Field,
    choices: Choices,
    known: &[Ulid],
) -> laravel::Result<Result<Rewritten, Refused>> {
    if let Some(also_in) = also_in(&field, known) {
        return Ok(Err(also_in));
    }
    let choices = choices.for_kind(field.kind);
    let types: Vec<Ulid> = field.places.iter().map(|place| place.item_type_id).collect();
    if let Some(taken) = taken(&choices.address, &types, Some(field.id)).await? {
        return Ok(Err(taken));
    }

    let before = Choices::of(&field).details();
    let details = journal::changes(
        before
            .into_iter()
            .zip(choices.details())
            .map(|((name, from), (_, to))| (name, from, to)),
    );
    let rewritten = Rewritten {
        name: choices.name.clone(),
        item_types: names(&types_of(&field)),
        details,
    };
    let Choices {
        name,
        address,
        help,
        settings,
    } = choices;
    update!(field {
        name: name,
        address: address,
        help: help,
        settings: settings
    })
    .await?;

    Ok(Ok(rewritten))
}

/// Take a field away from its type, unless it is the only one there. A shared field stays in the other types; any other
/// is deleted. Return the field.
pub async fn remove(by: &User, space: &Space, type_id: Ulid, id: Ulid) -> laravel::Result<Result<Field, Refused>> {
    let removed = locked(space, async {
        let Found {
            item_type,
            place,
            field,
        } = match locate(type_id, id).await? {
            Ok(found) => found,
            Err(refused) => return Ok(Err(refused)),
        };
        if let Some(last) = last_of(&field, Some(type_id)) {
            return Ok(Err(last));
        }
        if field.is_shared() {
            place.delete().await?;
        } else {
            field.clone().delete().await?;
        }

        Ok(Ok((item_type.plural_name, field)))
    })
    .await?;
    let (type_name, field) = match removed {
        Ok(removed) => removed,
        Err(refused) => return Ok(Err(refused)),
    };
    let action = if field.is_shared() {
        "shared_field.removed"
    } else {
        "field.deleted"
    };
    let details = json!({ "name": field.name, "item_type": type_name, "field_address": field.address });
    journal::record(space, by, action, details).await;

    Ok(Ok(field))
}

/// The refusal to touch types that the person wasn't told about: another manager just added the field to them. Load the
/// field with `with_types`, inside `locked`.
pub(super) fn also_in(field: &Field, known: &[Ulid]) -> Option<Refused> {
    let mut types = types_of(field);
    types.retain(|item_type| !known.contains(&item_type.id));

    (!types.is_empty()).then(|| Refused::AlsoIn(names(&types)))
}

/// The refusal to take a field away from the types where it is the only one: all those that use it, or a single one.
/// Load the field with `with_types`, inside `locked`.
pub(super) fn last_of(field: &Field, type_id: Option<Ulid>) -> Option<Refused> {
    let mut types = types_of(field);
    types.retain(|item_type| type_id.is_none_or(|id| id == item_type.id) && item_type.places.count() == 1);

    (!types.is_empty()).then(|| Refused::Last(names(&types)))
}

/// The refusal of an address that a field other than `id` has in one of these types. Ask inside `locked`: the database
/// only refuses the same address twice among the fields that belong to a type, not among the shared ones.
pub(super) async fn taken(address: &str, types: &[Ulid], id: Option<Ulid>) -> laravel::Result<Option<Refused>> {
    let places = FieldPlace::query()
        .filter(FieldPlace::item_type_id.is_in(types) & FieldPlace::field.exists_where(Field::address.eq(address)))
        .with((FieldPlace::item_type, FieldPlace::field))
        .get()
        .await?;

    Ok(places
        .into_iter()
        .filter(|place| Some(place.field_id) != id)
        .min_by_key(|place| place.item_type.position)
        .map(|place| Refused::Taken {
            item_type: place.item_type.plural_name.clone(),
            field: place.field.name.clone(),
        }))
}

pub(super) fn names(types: &[&ItemType]) -> Vec<String> {
    types.iter().map(|item_type| item_type.plural_name.clone()).collect()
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

/// The places of a type, with their fields and how many types use each.
async fn places(type_id: Ulid) -> laravel::Result<Vec<FieldPlace>> {
    FieldPlace::query()
        .filter(FieldPlace::item_type_id.eq(type_id))
        .order_by(FieldPlace::position)
        .with(FieldPlace::field.query(|fields| fields.with_count(Field::places)))
        .get()
        .await
}

/// The fields, with the types that use each, and how many fields those types have.
pub(super) fn with_types() -> Builder<Field> {
    Field::query().with(Field::places.with(FieldPlace::item_type.query(|types| types.with_count(ItemType::places))))
}

pub(super) async fn locate(type_id: Ulid, id: Ulid) -> laravel::Result<Result<Found, Refused>> {
    let Some(item_type) = ItemType::find(type_id).await? else {
        return Ok(Err(Refused::TypeGone));
    };
    let Some(field) = with_types().find(id).await? else {
        return Ok(Err(Refused::Gone));
    };
    let Some(place) = field.places.iter().find(|place| place.item_type_id == type_id).cloned() else {
        return Ok(Err(if field.is_shared() {
            Refused::NotHere
        } else {
            Refused::Gone
        }));
    };

    Ok(Ok(Found {
        item_type,
        place,
        field,
    }))
}
