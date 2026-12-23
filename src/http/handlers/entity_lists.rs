use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::EntityType;

/// The entity types, in the administrators' order, with how many entities each has: the way to the page of each, for
/// every signed-in user.
pub async fn index() -> laravel::Result<Page> {
    let mut entity_types = EntityType::in_order().get().await?;
    entity_types.load_count(EntityType::entities).await?;

    Ok(inertia::render(
        "EntityLists/Index",
        props! { entityTypes => entity_types },
    ))
}
