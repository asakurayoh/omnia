//! Answering with the reduced image of an item, an entity or a user.

use laravel::prelude::*;
use laravel::storage;
use laravel::str::Ulid;

use crate::actions::images;
use crate::models::Image;

/// The reduced image of `width`, when `id` is the one that `image`, the image a row has now, goes by; otherwise a 404.
/// Browsers keep it for good: another image has another address, and so do the same images made otherwise, through the
/// version that the pages add.
pub fn respond(image: Option<Image>, id: Ulid, width: u32) -> laravel::Result<Response> {
    let path = image
        .filter(|image| image.id == id)
        .and_then(|image| images::reduced_path(&image, width));
    let Some(path) = path else {
        return Err(laravel::abort(404));
    };

    Ok(storage::response(&path)?
        .with_header("cache-control", "private, max-age=31536000, immutable")
        .into_response())
}
