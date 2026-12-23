use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::models::{Entity, EntityType, Item, ItemType, PropertyFilters, SentFilters, User};
use crate::support::pagination;

/// A page of the user's items, of every type.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    render(&user, None).await
}

/// A page of the user's items, newest first, with their entities, and the item types they can add and the entity types
/// these link to, which everyone needs, not only those who manage them. With `of_type`, only the items of that type that
/// match the filters sent for its properties; every item has no filter, as the types don't have the same properties.
pub(super) async fn render(user: &User, of_type: Option<(&ItemType, &SentFilters)>) -> laravel::Result<Response> {
    let item_types = ItemType::ordered().await?;
    let item_type_id = of_type.map(|(item_type, _)| item_type.id);
    let mut filters = PropertyFilters::default();
    if let Some((shown, sent)) = of_type
        && let Some(item_type) = item_types.iter().find(|item_type| item_type.id == shown.id)
    {
        filters = PropertyFilters::read(sent, &item_type.properties).await?;
    }
    let items = Item::of(user, item_type_id, &filters).await?;
    if let Some(last_page) = pagination::past_the_end(&items) {
        return Ok(last_page.into_response());
    }

    let mut linked_entities = Entity::linked_to(items.items(), &item_types).await?;
    filters.name_entities(&mut linked_entities);

    Ok(inertia::render(
        "Collection",
        props! {
            itemTypeId => item_type_id,
            itemTypes => item_types,
            entityTypes => EntityType::ordered().await?,
            linkedEntities => linked_entities,
            items,
            filters,
        },
    )
    .into_response())
}
