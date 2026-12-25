use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::Setting;

/// While the setting is off, nothing about AI assistants exists, and those already connected are locked out.
#[middleware]
pub async fn require_assistants(request: Request, next: Next) -> laravel::Result<Response> {
    if !Setting::current().await?.assistants_enabled {
        return Err(laravel::abort(404));
    }

    Ok(next.run(request).await)
}
