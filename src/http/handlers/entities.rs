use std::collections::HashMap;

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Ulid;
use serde_json::Value;

use crate::actions::entities;
use crate::models::{Entity, EntityPolicy, EntityType, User};
use crate::support::pagination;

/// A page of a type's entities, for every signed-in user, in alphabetical order.
pub async fn index(mut entity_type: EntityType) -> laravel::Result<Response> {
    let entities = Entity::of(&entity_type).await?;
    if let Some(last_page) = pagination::past_the_end(&entities) {
        return Ok(last_page.into_response());
    }
    entity_type.load(EntityType::properties_in_order()).await?;

    Ok(inertia::render(
        "Entities/Index",
        props! {
            entityType => entity_type,
            entities,
        },
    )
    .into_response())
}

/// A new entity. Its values are checked against its type's properties by `actions::entities`.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreEntity {
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    entity_type_id: Ulid,
    #[serde(default)]
    values: HashMap<String, Value>,
    /// Add it even when another one has the same title.
    #[serde(default)]
    accept_duplicate: bool,
}

/// Then the list opens on the page that holds the new entity.
pub async fn store(Valid(form): Valid<StoreEntity>) -> laravel::Result<Redirect> {
    let entity = entities::create(form.entity_type_id, form.values, form.accept_duplicate).await?;

    let path = format!("/entities/{}", entity.entity_type.slug);
    Ok(Redirect::to(match entity.page().await? {
        1 => path,
        page => format!("{path}?page={page}"),
    }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEntity {
    #[serde(default)]
    values: HashMap<String, Value>,
    /// Save it even when another one has the same title.
    #[serde(default)]
    accept_duplicate: bool,
}

pub async fn update(mut entity: Entity, Valid(form): Valid<UpdateEntity>) -> laravel::Result<Redirect> {
    entities::update(&mut entity, form.values, form.accept_duplicate).await?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, entity: Entity) -> laravel::Result<Redirect> {
    user.authorize(EntityPolicy::delete, &entity).await?;
    entities::delete(entity).await?;

    Ok(Redirect::back())
}
