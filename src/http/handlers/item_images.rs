use laravel::prelude::*;
use laravel::str::Ulid;

use crate::models::{Item, ItemPolicy, User};
use crate::support::reduced_images;

/// A reduced image of the item, or of one of its galleries, for its owner.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    item: Item,
    Params((_, id, width)): Params<(Ulid, Ulid, u32)>,
) -> laravel::Result<Response> {
    user.authorize(ItemPolicy::manage, &item).await?;

    reduced_images::respond(item.images(), id, width).await
}
