use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::visits;

/// Hide from a visitor what only makes sense for the members of the space, like leaving it.
#[middleware]
pub async fn only_members(request: Request, next: Next) -> laravel::Result<Response> {
    laravel::abort_if(visits::is_under_way(), 404)?;

    Ok(next.run(request).await)
}
