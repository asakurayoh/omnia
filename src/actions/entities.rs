//! The entities of each type, shared by every user. Each write loads the entity's type with its properties first: the
//! values are checked against them, its header gives the title, and the activity log names them (see
//! `Entity::before_activity_logged`).

use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;
use serde_json::Value;
use spatie_activitylog::{ActivityLog, without_logging};

use crate::models::{Entity, EntityType, resolve_values};

/// A new entity of the type `entity_type_id`. Unless `accept_duplicate`, a title that another one already has is
/// refused (see [`refuse_duplicate`]).
pub async fn create(
    entity_type_id: Ulid,
    fields: HashMap<String, Value>,
    accept_duplicate: bool,
) -> laravel::Result<Entity> {
    db::transaction(async move |_| {
        let Some(entity_type) = locked_type(entity_type_id).await? else {
            invalid!("entity_type_id" => "errors.invalid");
        };
        let values = resolve_values(&entity_type.properties, fields)?;
        let title = entity_type.header.title(&values);
        if !accept_duplicate {
            refuse_duplicate(entity_type.id, title.as_deref(), None).await?;
        }

        // The created entity comes back without its type, which the entry names: it's logged once loaded.
        let mut entity = without_logging(async {
            create!(Entity {
                entity_type_id: entity_type.id,
                values,
                title,
            })
            .await
        })
        .await?;
        load_type(&mut entity).await?;
        ActivityLog::default().record_event(&entity, "created", None).await?;

        Ok(entity)
    })
    .await
}

/// Replace the entity's values; its type never changes. Unless `accept_duplicate`, a new title that another one already
/// has is refused (see [`refuse_duplicate`]).
pub async fn update(
    entity: &mut Entity,
    fields: HashMap<String, Value>,
    accept_duplicate: bool,
) -> laravel::Result<()> {
    db::transaction(async move |_| {
        locked_type(entity.entity_type_id).await?;
        // Read again once locked: a change of the header may just have given it another title.
        *entity = Entity::find_or_fail(entity.id).await?;
        load_type(entity).await?;
        let values = resolve_values(&entity.entity_type.properties, fields)?;
        let title = entity.entity_type.header.title(&values);
        if !accept_duplicate && title != entity.title {
            refuse_duplicate(entity.entity_type_id, title.as_deref(), Some(entity.id)).await?;
        }
        update!(entity { values, title }).await?;

        Ok(())
    })
    .await
}

pub async fn delete(mut entity: Entity) -> laravel::Result<()> {
    load_type(&mut entity).await?;
    entity.delete().await
}

/// Refuse a title that another entity of the type already has, with that entity's title as the error on `duplicate`, so
/// that the page asks before sending it again with `accept_duplicate`. Untitled entities are never duplicates.
async fn refuse_duplicate(entity_type: Ulid, title: Option<&str>, except: Option<Ulid>) -> laravel::Result<()> {
    if let Some(title) = title
        && let Some(existing) = Entity::same_title(entity_type, title, except).await?
    {
        invalid!("duplicate" => existing);
    }

    Ok(())
}

/// The type with its properties, whose header can't change until the end of the transaction: the title would no longer
/// be the one it gives.
async fn locked_type(id: Ulid) -> laravel::Result<Option<EntityType>> {
    EntityType::query()
        .with(EntityType::properties_in_order())
        .shared_lock()
        .find(id)
        .await
}

async fn load_type(entity: &mut Entity) -> laravel::Result<()> {
    entity
        .load(Entity::entity_type.with(EntityType::properties_in_order()))
        .await
}
