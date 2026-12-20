use laravel::http::{Next, middleware};
use laravel::prelude::*;
use spatie_honeypot::{Honeypot, ProtectAgainstSpam, RedirectBackResponder};

/// Sends a form that fills the honeypot's trap, or lacks its token, back where it came from without running the
/// handler.
#[middleware]
pub async fn protect_against_spam(request: Request, next: Next) -> laravel::Result<Response> {
    let honeypot = laravel::resolve::<Honeypot>().await?;

    ProtectAgainstSpam::new(Honeypot::clone(&honeypot))
        .respond_with(RedirectBackResponder)
        .handle(request, next)
        .await
}
