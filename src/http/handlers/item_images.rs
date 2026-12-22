use laravel::prelude::*;
use laravel::storage;
use laravel::str::Ulid;

use crate::actions::images;
use crate::models::{Item, ItemPolicy, User};

/// A reduced image of the item. Its address never gives another image, so a browser keeps it for good.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    item: Item,
    Params((_, id, width)): Params<(Ulid, Ulid, u32)>,
) -> laravel::Result<Response> {
    user.authorize(ItemPolicy::manage, &item).await?;

    let path = item
        .image
        .filter(|image| image.id == id)
        .and_then(|image| images::reduced_path(&image, width));
    let Some(path) = path else {
        return Err(laravel::abort(404));
    };

    Ok(storage::response(&path)?
        .with_header("cache-control", "private, max-age=31536000, immutable")
        .into_response())
}
