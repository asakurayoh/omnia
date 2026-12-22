use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::models::{Entity, EntityType, Item, ItemType, User};
use crate::support::pagination;

/// A page of the user's items, of every type.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    render(&user, None).await
}

/// A page of the user's items, newest first, only those of `item_type` when it is given, with the titles of their
/// entities, and the item types they can add and the entity types these link to, which everyone needs, not only those
/// who manage them.
pub(super) async fn render(user: &User, item_type: Option<&ItemType>) -> laravel::Result<Response> {
    let item_type_id = item_type.map(|item_type| item_type.id);
    let items = Item::of(user, item_type_id).await?;
    if let Some(last_page) = pagination::past_the_end(&items) {
        return Ok(last_page.into_response());
    }

    let item_types = ItemType::ordered().await?;
    let entity_titles = Entity::titles(items.items(), &item_types).await?;

    Ok(inertia::render(
        "Collection",
        props! {
            itemTypeId => item_type_id,
            itemTypes => item_types,
            entityTypes => EntityType::ordered().await?,
            entityTitles => entity_titles,
            items,
        },
    )
    .into_response())
}
