use laravel::http::{Next, middleware};
use laravel::prelude::*;
use spatie_activitylog::without_logging;

use crate::actions::activity_log;
use crate::models::User;

/// Everything the signed-in user's request writes to the activity log is theirs, model events included.
#[middleware]
pub async fn attribute_activity(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;

    Ok(match user {
        Some(user) => activity_log::as_user(&user, next.run(request)).await,
        None => next.run(request).await,
    })
}

/// Nothing the request does is in the activity log, whoever is signed in: for the dev toolbar's shortcuts.
#[middleware]
pub async fn skip_activity_log(request: Request, next: Next) -> Response {
    without_logging(next.run(request)).await
}
