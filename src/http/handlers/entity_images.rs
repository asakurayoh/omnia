use laravel::prelude::*;
use laravel::str::Ulid;

use crate::models::{Entity, User};
use crate::support::reduced_images;

/// A reduced image of the entity, or of one of its galleries, for every signed-in user, like the entity itself.
pub async fn show(
    Authenticated(_): Authenticated<User>,
    entity: Entity,
    Params((_, id, width)): Params<(Ulid, Ulid, u32)>,
) -> laravel::Result<Response> {
    reduced_images::respond(entity.images(), id, width).await
}
