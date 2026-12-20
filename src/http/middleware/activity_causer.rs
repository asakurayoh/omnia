use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::activity_log;
use crate::models::{Author, User};

/// Everything the signed-in user's request writes to the activity log is theirs, model events included.
#[middleware]
pub async fn attribute_activity(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;

    Ok(match user {
        Some(user) => activity_log::as_user(&user, next.run(request)).await,
        None => next.run(request).await,
    })
}

/// What the dev toolbar's shortcuts record is shown as [Dev toolbar], whoever is signed in.
#[middleware]
pub async fn attribute_to_dev_toolbar(request: Request, next: Next) -> Response {
    activity_log::as_author(Author::DevToolbar, next.run(request)).await
}
