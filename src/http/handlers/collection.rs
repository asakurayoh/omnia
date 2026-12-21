use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::models::{Entity, EntityType, Item, ItemType, User};
use crate::support::pagination;

/// A page of the user's items, newest first, with the titles of their entities, and the item types they can add and the
/// entity types these link to, which everyone needs, not only those who manage them.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let items = Item::of(&user).await?;
    if let Some(last_page) = pagination::past_the_end(&items) {
        return Ok(last_page.into_response());
    }

    Ok(inertia::render(
        "Collection",
        props! {
            itemTypes => ItemType::ordered().await?,
            entityTypes => EntityType::ordered().await?,
            entityTitles => Entity::titles(items.items()).await?,
            items,
        },
    )
    .into_response())
}
