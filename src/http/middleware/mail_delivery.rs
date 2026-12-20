use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::support;

/// Sign-in codes only exist where emails reach people: elsewhere their pages are a 404.
#[middleware]
pub async fn require_mail_delivery(request: Request, next: Next) -> laravel::Result<Response> {
    if !support::mail::delivers() {
        return Err(laravel::abort(404));
    }

    Ok(next.run(request).await)
}
