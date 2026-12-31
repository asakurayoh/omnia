use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Hide the administration from everyone else.
#[middleware]
pub async fn only_superadmins(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let is_superadmin = auth.user().await?.is_some_and(|user| user.superadmin);
    laravel::abort_unless(is_superadmin, 404)?;

    Ok(next.run(request).await)
}
