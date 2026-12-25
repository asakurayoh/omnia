use std::fmt::Display;

use laravel::console::{Console, command};
use laravel::stream::TryStreamExt;

use crate::actions::images::Regeneration;
use crate::actions::{entities, items, profile_pictures};
use crate::models::{Entity, Item, User};

/// Make the reduced images of every image again from their originals, while Omnia runs or not.
#[command("images:regenerate")]
pub async fn images_regenerate(console: &mut Console) -> laravel::Result<u8> {
    let mut counts = Counts::default();

    let mut with_image = Item::with_image();
    while let Some(item) = with_image.try_next().await? {
        let regeneration = items::regenerate_image(item.id).await?;
        let name = format_args!("Item {} ({}, of {})", item.id, item.item_type.singular, item.user.email);
        counts.add(regeneration, name, console);
    }

    let mut with_image = Entity::with_image();
    while let Some(entity) = with_image.try_next().await? {
        let regeneration = entities::regenerate_image(entity.id).await?;
        let name = format_args!("Entity {} ({})", entity.id, entity.entity_type.singular);
        counts.add(regeneration, name, console);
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
