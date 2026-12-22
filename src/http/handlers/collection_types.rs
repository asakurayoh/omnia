use laravel::prelude::*;

use super::collection;
use crate::models::{ItemType, User};

/// A page of the user's items of one type.
pub async fn show(Authenticated(user): Authenticated<User>, item_type: ItemType) -> laravel::Result<Response> {
    collection::render(&user, Some(&item_type)).await
}
