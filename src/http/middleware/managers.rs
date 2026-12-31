use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::Role;

/// Refuse everyone but the managers of the space and its visitors. `enter_space` comes first: it hides the space from
/// anyone else.
#[middleware]
pub async fn only_managers(request: Request, next: Next) -> laravel::Result<Response> {
    let is_manager = request.extension::<Role>() == Some(&Role::Manager);
    laravel::abort_unless(is_manager, 403)?;

    Ok(next.run(request).await)
}
