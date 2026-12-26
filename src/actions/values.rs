//! The values of items and of entities, as their forms send them: checked against the properties of their type, and
//! logged with the entities they link to.

use std::collections::{HashMap, HashSet};

use laravel::db::Json;
use laravel::str::Ulid;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};
use spatie_activitylog::ActivityModel;

use crate::actions::activity_log;
use crate::actions::galleries::Galleries;
use crate::models::{
    Entity, Link, LinkValue, PropertyKind, PropertyValues, SentValues, TypeProperty, TypeRules, ValueError, entity_id,
    entity_ids, is_empty, resolve_values, without_galleries,
};

/// The values of the form, once checked. The entities they link to can't be deleted until the end of the transaction.
/// The images of its galleries come from `galleries`, which makes their files once the caller has checked everything
/// else. `rules` are those between the properties. `errors` are those already found in the form, to refuse it with them
/// all.
pub async fn checked<P: TypeProperty>(
    properties: &[P],
    rules: Option<&TypeRules>,
    sent: SentValues,
    galleries: &Galleries,
    errors: InvalidInput,
) -> laravel::Result<PropertyValues> {
    let SentValues { fields, accepted, .. } = sent;
    let ids: Vec<Ulid> = properties
        .iter()
        .filter_map(|property| Some(property.entities_in(fields.get(&property.id().to_string())?)))
        .flatten()
        .collect();
    let types = Entity::hold(&ids).await?;

    resolve_values(properties, rules, fields, errors, |property, value| {
        match property.kind() {
            PropertyKind::Entity => checked_links(property, &value, &types, &accepted),
            PropertyKind::Gallery => galleries.checked(property, &value),
            kind => {
                let accepts_format = accepted.contains(&property.id().to_string());

                Ok(kind.check(value, property.rules(), accepts_format)?)
            }
        }
    })
}

/// The links of the form, as they are stored, in their order. A property that takes a single entity has one at
/// most. One that takes several has each once, unless it associates a value with them: its rows are then kept as they
/// are, even identical ones. An error in a list of several is under its row. `types` has the type of each entity that
/// exists, and `accepted` is that of [`SentValues`].
fn checked_links(
    property: &impl TypeProperty,
    value: &Value,
    types: &HashMap<Ulid, Ulid>,
    accepted: &HashSet<String>,
) -> Result<Value, ValueError> {
    let rows = value.as_array().ok_or("errors.invalid")?;
    let link_value = property.link_value();
    if !property.multiple() && rows.len() > 1 {
        return Err("errors.invalid".into());
    }

    let mut linked = HashSet::new();
    let mut stored = Vec::with_capacity(rows.len());
    let mut errors = Vec::new();
    for (position, row) in rows.iter().enumerate() {
        let accepts_format = accepted.contains(&format!("{}.{position}", property.id()));
        match checked_link(property, row, types, accepts_format) {
            Ok(link) if link_value.is_none() && !linked.insert(link.entity) => {
                errors.push((position, "errors.invalid".into()));
            }
            Ok(link) => stored.push(link.stored(link_value.is_some())),
            Err(message) => errors.push((position, message)),
        }
    }

    match errors.first() {
        None => Ok(stored.into()),
        Some(_) if property.multiple() => Err(ValueError::Rows(errors)),
        Some((_, message)) => Err(message.clone().into()),
    }
}

/// One link of the form: an entity of the property's type, with a value that fits what the property associates.
fn checked_link(
    property: &impl TypeProperty,
    row: &Value,
    types: &HashMap<Ulid, Ulid>,
    accepts_format: bool,
) -> Result<Link, String> {
    let is_of_type =
        |id: Ulid, entity_type: Option<Ulid>| entity_type.is_some() && types.get(&id).copied() == entity_type;

    let mut link = Link::read(row).ok_or("errors.invalid")?;
    if !is_of_type(link.entity, property.entity_type()) {
        return Err("errors.invalid".into());
    }

    link.value = match (property.link_value(), link.value.filter(|value| !is_empty(value))) {
        (None, Some(_)) => return Err("errors.invalid".into()),
        (Some(LinkValue { required: true, .. }), None) => return Err("errors.required".into()),
        (Some(expected), Some(value)) if expected.kind == PropertyKind::Entity => {
            if !entity_id(&value).is_some_and(|id| is_of_type(id, expected.entity_type_id)) {
                return Err("errors.invalid".into());
            }
            Some(value)
        }
        (Some(expected), Some(value)) => Some(expected.kind.check(value, expected.rules.as_ref(), accepts_format)?),
        (_, None) => None,
    };

    Ok(link)
}

/// Log the write of `record` with the title it has now, and those of the entities of its values, those before included,
/// so that the entry still reads once they're renamed or gone, and with what happened to its images, in `images`: its
/// galleries are left out of its values.
pub async fn record<M: ActivityModel + Clone, P: TypeProperty>(
    record: &M,
    event: &str,
    old: Option<&M>,
    properties: &[P],
    values_of: impl Fn(&mut M) -> &mut Json<PropertyValues>,
    title: Option<&str>,
    images: Map<String, Value>,
) -> laravel::Result<()> {
    let mut ids = Vec::new();
    let mut logged = |written: &M| {
        let mut written = written.clone();
        let values = values_of(&mut written);
        *values = without_galleries(values).into();
        ids.extend(entity_ids(properties, values));

        written
    };
    let (record, old) = (logged(record), old.map(&mut logged));
    let mut entities = Map::new();
    for entity in Entity::query()
        .with(Entity::entity_type)
        .filter(Entity::id.is_in(&ids))
        .get()
        .await?
    {
        let name = json!({ "title": entity.title, "singular": entity.entity_type.singular });
        entities.insert(entity.id.to_string(), name);
    }

    let mut properties = images;
    properties.insert("title".into(), title.into());
    if !entities.is_empty() {
        properties.insert("entities".into(), entities.into());
    }

    // On the heap, as every step of a save adds to the stack.
    Box::pin(activity_log::record_event(&record, event, old.as_ref(), properties)).await
}
