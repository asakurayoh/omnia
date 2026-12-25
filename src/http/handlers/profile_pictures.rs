use laravel::http::UploadedFile;
use laravel::prelude::*;

use crate::actions::images::ImageChange;
use crate::actions::profile_pictures;
use crate::models::{ImageCrop, Picture, User};
use crate::support::toast;

/// The signed-in user's own picture: the route names no user.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePicture {
    #[validate(invalid = "errors.invalid")]
    picture: Picture,
    /// Without it nor `remove_image`, the user keeps their image; with both, the file wins.
    #[validate(invalid = "errors.image_type")]
    image: Option<UploadedFile>,
    #[serde(default)]
    remove_image: bool,
    /// The visible area of the image, which a new one needs.
    #[validate(invalid = "errors.invalid")]
    image_crop: Option<ImageCrop>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdatePicture>,
) -> laravel::Result<Redirect> {
    let image = ImageChange::from_form(form.image, form.remove_image).await?;
    profile_pictures::update(&user, form.picture, image, form.image_crop).await?;

    toast::success("profile.saved")?;

    Ok(Redirect::to("/profile"))
}
