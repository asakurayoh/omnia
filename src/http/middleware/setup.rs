use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::setup;

/// Until the first administrator exists, every page leads to setup.
#[middleware]
pub async fn redirect_to_setup(request: Request, next: Next) -> laravel::Result<Response> {
    if !setup::completed().await? {
        return Ok(Redirect::to("/setup").into_response());
    }

    Ok(next.run(request).await)
}
