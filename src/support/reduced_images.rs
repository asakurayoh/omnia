//! Answering with the reduced image of an item, an entity or a user.

use laravel::prelude::*;
use laravel::storage;
use laravel::str::Ulid;

use crate::actions::images;
use crate::models::Image;

/// The reduced image of `width`, when `id` is the one that an image of `images`, those a row has now, goes by;
/// otherwise a 404, also when its file is missing, as for a width added since. Browsers keep the image for good:
/// another image has another address, and so do the same images made otherwise, through the version that the pages add.
pub async fn respond(images: impl IntoIterator<Item = Image>, id: Ulid, width: u32) -> laravel::Result<Response> {
    let path = images
        .into_iter()
        .find(|image| image.id == id)
        .and_then(|image| images::reduced_path(&image, width));
    let Some(path) = path else {
        return Err(laravel::abort(404));
    };
    // A missing file would be a 404 that browsers keep for good too, even once `images:regenerate` has made it.
    if !storage::exists(&path).await? {
        return Err(laravel::abort(404));
    }

    Ok(storage::response(&path)?
        .with_header("cache-control", "private, max-age=31536000, immutable")
        .into_response())
}
