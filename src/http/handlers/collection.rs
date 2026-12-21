use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::models::{Item, ItemType, User};

/// A page of the user's items, newest first, and the item types they can add, which everyone needs, not only those who
/// manage them.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let items = Item::of(&user).await?;
    // Its last item was just deleted, or the address is an old one...
    if items.current_page() > items.last_page() {
        return Ok(Redirect::to(items.url(items.last_page())).into_response());
    }

    Ok(inertia::render(
        "Collection",
        props! {
            itemTypes => ItemType::ordered().await?,
            items,
        },
    )
    .into_response())
}
