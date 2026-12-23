use laravel::prelude::*;
use laravel::str::Ulid;
use serde::Serialize;

use crate::models::{Entity, EntityType, LinkedEntities};

#[laravel::query]
pub struct EntitySearch {
    #[serde(default)]
    search: String,
    /// Those already linked to, when it can have each only once.
    #[serde(default)]
    except: Vec<Ulid>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityOptions {
    entities: Vec<Entity>,
    /// Those that `entities` link to, by id, for their titles and subtitles.
    linked_entities: LinkedEntities,
}

/// The entities of a type that a property can link to, for every signed-in user, as its field searches them.
pub async fn index(
    mut entity_type: EntityType,
    Query(query): Query<EntitySearch>,
) -> laravel::Result<Json<EntityOptions>> {
    let entities = Entity::options(&entity_type, &query.search, &query.except).await?;
    entity_type.load(EntityType::properties_in_order()).await?;
    let linked_entities = Entity::linked_to_entities(&entities, &entity_type).await?;

    Ok(Json(EntityOptions {
        entities,
        linked_entities,
    }))
}
