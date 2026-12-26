use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Added, AddedFilters, EntityType, ItemType, PropertyChart, User};

/// The statistics of all the user's items.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<AddedFilters>,
) -> laravel::Result<Page> {
    render(user, None, filters).await
}

/// The statistics of the user's items, only those of `of_type` when it's given, with the types that the form of a new
/// item needs. The number of items of each type is in the shared `collectionMenu`. Another period only asks for
/// `added`.
pub(super) async fn render(user: User, of_type: Option<ItemType>, filters: AddedFilters) -> laravel::Result<Page> {
    let item_type_id = of_type.as_ref().map(|item_type| item_type.id);
    let added = Added::of(&user, item_type_id, filters).await?;

    Ok(inertia::render(
        "Statistics",
        props! {
            itemTypeId => item_type_id,
            itemTypes => inertia::lazy(ItemType::ordered),
            entityTypes => inertia::lazy(EntityType::ordered),
            added,
            charts => inertia::lazy(async move || match of_type {
                Some(item_type) => PropertyChart::of(&user, item_type).await,
                None => Ok(Vec::new()),
            }),
        },
    ))
}
