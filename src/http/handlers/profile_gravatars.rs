use laravel::http::StatusCode;
use laravel::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use laravel::prelude::*;

use crate::actions::gravatar;
use crate::models::User;

/// The signed-in user's Gravatar, which their browser keeps for a day. The profile shows it before it's saved, so the
/// user may still have another picture. A missing one is kept 5 minutes, for a user who goes to add one.
pub async fn show(Authenticated(user): Authenticated<User>) -> Response {
    match gravatar::picture(&user.email).await {
        Some(picture) => picture
            .contents
            .into_response()
            .with_header(CONTENT_TYPE, picture.content_type)
            .with_header(CACHE_CONTROL, "private, max-age=86400"),
        None => StatusCode::NOT_FOUND
            .into_response()
            .with_header(CACHE_CONTROL, "private, max-age=300"),
    }
}
