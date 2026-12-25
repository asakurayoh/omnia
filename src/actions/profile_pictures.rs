//! The picture of a user on the button of the account menu: the icon, their Gravatar or their own image.

use laravel::db;
use laravel::model::update;
use laravel::validation::invalid;
use serde_json::{Map, Value, json};
use spatie_activitylog::without_logging;

use crate::actions::activity_log::Entry;
use crate::actions::images::{self, ImageChange, Regeneration};
use crate::models::{ImageCrop, LogName, Picture, User};

/// Show `picture`, make `image` to the user's image, and show the area `image_crop` of it. Without one, an image that
/// stays keeps its area. The image stays too when another picture shows.
pub async fn update(
    user: &User,
    picture: Picture,
    image: ImageChange,
    image_crop: Option<ImageCrop>,
) -> laravel::Result<()> {
    let id = user.id;

    db::transaction(async move |_| {
        // Two changes at once would each replace the same image, and leave the files of one behind.
        let Some(mut user) = User::lock(id).await? else {
            return Err(laravel::abort(404));
        };
        let old = user.clone();

        let kept_crop = match image {
            ImageChange::Keep => user.image_crop,
            _ => None,
        };
        // A refusal under it rolls back, which deletes the files of a new image.
        let (image, image_event) = images::apply(image, user.image.clone()).await?;
        if picture == Picture::Image && image.is_none() {
            invalid!("image" => "errors.image_required");
        }
        let image_crop = match &image {
            Some(image) => {
                let Some(crop) = image_crop.or(kept_crop).filter(|crop| crop.fits(image)) else {
                    invalid!("image_crop" => "errors.invalid");
                };
                Some(crop)
            }
            None => None,
        };

        without_logging(async {
            update!(user {
                picture,
                image,
                image_crop
            })
            .await
        })
        .await?;
        record(&user, &old, image_event).await
    })
    .await
}

/// Make the reduced images of the user's image again, under a lock that keeps a change of their picture waiting.
pub async fn regenerate_image(id: u64) -> laravel::Result<Regeneration> {
    db::transaction(async move |_| {
        let user = User::query().shared_lock().find(id).await?;

        images::regenerate(user.and_then(|user| user.image)).await
    })
    .await
}

/// Log what changed, if anything. The model's own event would skip an image replaced by another with the same area.
async fn record(user: &User, old: &User, image_event: Option<&'static str>) -> laravel::Result<()> {
    let mut before = Map::new();
    let mut after = Map::new();
    if user.picture != old.picture {
        before.insert("picture".into(), json!(old.picture));
        after.insert("picture".into(), json!(user.picture));
    }
    if user.image_crop != old.image_crop {
        before.insert("image_crop".into(), json!(old.image_crop));
        after.insert("image_crop".into(), json!(user.image_crop));
    }
    if after.is_empty() && image_event.is_none() {
        return Ok(());
    }

    let mut properties = images::logged(image_event);
    properties.extend(user.logged_identity());

    Entry::new(LogName::Users, "updated")
        .about(user)
        .changes(before, after)
        .with(Value::Object(properties))
        .record()
        .await
}
