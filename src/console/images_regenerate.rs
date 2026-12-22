use laravel::console::{Console, command};
use laravel::stream::TryStreamExt;

use crate::actions::images::Regeneration;
use crate::actions::items;
use crate::models::Item;

/// Make the reduced images of every image again from their originals, while Omnia runs or not.
#[command("images:regenerate")]
pub async fn images_regenerate(console: &mut Console) -> laravel::Result<u8> {
    let mut regenerated = 0;
    let mut failed = 0;

    let mut items = Item::with_image();
    while let Some(item) = items.try_next().await? {
        let problem = match items::regenerate_image(item.id).await? {
            Regeneration::Done => {
                regenerated += 1;
                continue;
            }
            Regeneration::NoImage => continue,
            Regeneration::MissingOriginal(path) => format!("its original is missing, {path}"),
            Regeneration::UnreadableOriginal(path) => format!("its original can't be read, {path}"),
        };

        failed += 1;
        console.error(format!(
            "Item {} ({}, of {}): {problem}",
            item.id, item.item_type.singular, item.user.email
        ));
    }

    let images = if regenerated == 1 { "image" } else { "images" };
    if failed > 0 {
        console.error(format!("{regenerated} {images} regenerated, {failed} failed."));

        return Ok(1);
    }

    if regenerated == 0 {
        console.info("There is no image to regenerate.");
    } else {
        console.success(format!("{regenerated} {images} regenerated."));
    }

    Ok(0)
}
