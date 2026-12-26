use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::galleries;
use crate::models::User;

/// One image for a gallery, sent before the form that saves it.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreSentImage {
    #[validate(invalid = "errors.image_type")]
    image: Option<UploadedFile>,
}

/// Answers with the image as the pages have it. No route serves its files until it's saved.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreSentImage>,
) -> laravel::Result<Json<Value>> {
    let Some(file) = form.image else {
        invalid!("image" => "errors.required");
    };
    let image = galleries::send(&user, file.bytes().await?).await?;

    Ok(Json(
        json!({ "id": image.id, "width": image.width, "height": image.height }),
    ))
}
