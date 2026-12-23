use laravel::prelude::*;

use crate::models::{ActivityLogPolicy, Entity, History, User};

/// The changes of the entity, for every signed-in user, like the entity itself; only those who may view the activity
/// log get their authors.
pub async fn show(Authenticated(user): Authenticated<User>, entity: Entity) -> laravel::Result<Json<History>> {
    let with_authors = user.can(ActivityLogPolicy::view, ()).await?;

    Ok(Json(History::of(&entity, with_authors).await?))
}
