use laravel::inertia::Page;
use laravel::prelude::*;

use super::statistics;
use crate::models::{AddedFilters, ItemType, User};

/// The statistics of the user's items of one type.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    item_type: ItemType,
    Query(filters): Query<AddedFilters>,
) -> laravel::Result<Page> {
    statistics::render(user, Some(item_type), filters).await
}
