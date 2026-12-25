use std::collections::HashMap;

use laravel::prelude::*;
use laravel::str::Ulid;
use serde::Serialize;

use crate::actions::entities;
use crate::models::{Entity, EntityPolicy, EntityType, Item, LinkedEntities, User};

#[laravel::query]
pub struct OtherEntity {
    /// The entity to merge with, of the same type.
    with: Ulid,
}

/// Two entities before they're merged, with what uses each. A link between the two isn't counted: it goes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comparison {
    /// The one asked for, then the other.
    entities: [Entity; 2],
    /// Those that `entities` link to, by id.
    linked_entities: LinkedEntities,
    /// How many items of every user use each, by entity id, without those at 0.
    item_counts: HashMap<Ulid, u64>,
    /// How many other entities of each type use each, by entity id then type id, the same way.
    entity_counts: HashMap<Ulid, HashMap<Ulid, u64>>,
}

/// What the dialog that merges two entities compares, for those who can delete them.
pub async fn create(
    Authenticated(user): Authenticated<User>,
    entity: Entity,
    Query(query): Query<OtherEntity>,
) -> laravel::Result<Json<Comparison>> {
    user.authorize(EntityPolicy::delete, &entity).await?;
    let other = entities::other_to_merge(&entity, query.with).await?;
    let entity_type = EntityType::query()
        .with(EntityType::properties_in_order())
        .find_or_fail(entity.entity_type_id)
        .await?;
    let item_counts = Item::counts_by_entity(&[entity.id, other.id], None).await?;
    let entity_counts = Entity::counts_beside([&entity, &other], &entity_type).await?;
    let entities = [entity, other];

    Ok(Json(Comparison {
        linked_entities: Entity::linked_to_entities(&entities, &entity_type).await?,
        entities,
        item_counts,
        entity_counts,
    }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct MergeEntities {
    /// The entity to delete.
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    with: Ulid,
}

/// Merge the other entity into the one of the address, which is kept.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    entity: Entity,
    Valid(form): Valid<MergeEntities>,
) -> laravel::Result<Redirect> {
    user.authorize(EntityPolicy::delete, &entity).await?;
    entities::merge(entity, form.with).await?;

    Ok(Redirect::back())
}
