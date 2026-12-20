use laravel::prelude::*;

use crate::actions::dev;
use crate::http::handlers::dev::setup_tokens;

/// Empty the application, sign everyone out and show a new setup token.
pub async fn store(session: Session) -> laravel::Result<Redirect> {
    dev::reset().await?;
    session.invalidate()?;

    setup_tokens::store().await
}
