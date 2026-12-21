use laravel::prelude::*;

use crate::models::{Entity, EntityType};

#[laravel::query]
pub struct EntitySearch {
    #[serde(default)]
    search: String,
}

/// The entities of a type that a property of an item can link to, for every signed-in user, as its field searches them.
pub async fn index(entity_type: EntityType, Query(query): Query<EntitySearch>) -> laravel::Result<Json<Vec<Entity>>> {
    Ok(Json(Entity::options(&entity_type, &query.search).await?))
}
