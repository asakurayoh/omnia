use laravel::prelude::*;

use crate::models::{History, Item, ItemPolicy, User};

/// The changes of the item, for its owner: without their author, since only the owner makes them.
pub async fn show(Authenticated(user): Authenticated<User>, item: Item) -> laravel::Result<Json<History>> {
    user.authorize(ItemPolicy::view_history, &item).await?;

    Ok(Json(History::of(&item, false).await?))
}
