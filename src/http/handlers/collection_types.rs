use laravel::prelude::*;

use super::collection;
use crate::models::{ItemType, SentFilters, User};

/// A page of the user's items of one type that match the filters of the address.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    item_type: ItemType,
    Query(filters): Query<SentFilters>,
) -> laravel::Result<Response> {
    collection::render(&user, Some((&item_type, &filters)), None).await
}
