use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Item, ItemType, User};

/// The user's items, newest first, and the item types they can add, which everyone needs, not only those who manage
/// them.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Collection",
        props! {
            itemTypes => ItemType::ordered().await?,
            items => Item::of(&user).await?,
        },
    ))
}
