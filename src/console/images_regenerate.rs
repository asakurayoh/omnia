use std::fmt::Display;

use laravel::console::{Console, command};
use laravel::stream::TryStreamExt;

use crate::actions::images::Regeneration;
use crate::actions::{entities, galleries, items, profile_pictures};
use crate::models::{Entity, Item, SentImage, User, gallery_images};

/// Make the reduced images of every image again from their originals, while Omnia runs or not.
#[command("images:regenerate")]
pub async fn images_regenerate(console: &mut Console) -> laravel::Result<u8> {
    let mut counts = Counts::default();

    let mut with_images = Item::with_images();
    while let Some(item) = with_images.try_next().await? {
        let regeneration = items::regenerate_image(item.id).await?;
        let name = format!("Item {} ({}, of {})", item.id, item.item_type.singular, item.user.email);
        counts.add(regeneration, &name, console);
        for image in gallery_images(&item.values) {
            let regeneration = items::regenerate_gallery_image(item.id, image.id).await?;
            counts.add(regeneration, &name, console);
        }
    }

    let mut with_images = Entity::with_images();
    while let Some(entity) = with_images.try_next().await? {
        let regeneration = entities::regenerate_image(entity.id).await?;
        let name = format!("Entity {} ({})", entity.id, entity.entity_type.singular);
        counts.add(regeneration, &name, console);
        for image in gallery_images(&entity.values) {
            let regeneration = entities::regenerate_gallery_image(entity.id, image.id).await?;
            counts.add(regeneration, &name, console);
        }
    }

    // Those sent for a gallery whose form may still be saved.
    let mut waiting = SentImage::query().lazy_by_id(100);
    while let Some(sent) = waiting.try_next().await? {
        let regeneration = galleries::regenerate_sent(sent.id).await?;
        counts.add(regeneration, format_args!("Image {}, not saved yet", sent.id), console);
    }

    let mut with_image = User::with_image();
    while let Some(user) = with_image.try_next().await? {
        let regeneration = profile_pictures::regenerate_image(user.id).await?;
        let name = format_args!("User {} ({})", user.id, user.email);
        counts.add(regeneration, name, console);
    }

    let Counts { regenerated, failed } = counts;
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

#[derive(Default)]
struct Counts {
    regenerated: u32,
    failed: u32,
}

impl Counts {
    /// Count what came of an image, and report the original that can't be used, with the `name` of what it belongs to.
    fn add(&mut self, regeneration: Regeneration, name: impl Display, console: &mut Console) {
        let problem = match regeneration {
            Regeneration::Done => {
                self.regenerated += 1;
                return;
            }
            Regeneration::NoImage => return,
            Regeneration::MissingOriginal(path) => format!("its original is missing, {path}"),
            Regeneration::UnreadableOriginal(path) => format!("its original can't be read, {path}"),
        };

        self.failed += 1;
        console.error(format!("{name}: {problem}"));
    }
}
