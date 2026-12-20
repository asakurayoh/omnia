use laravel::prelude::*;

use crate::actions::login_codes;
use crate::http::handlers::dev::{explain, reveal};
use crate::http::handlers::login_codes::EMAIL;

/// A new sign-in code for the address waiting on the code page. The code is kept hashed, so the emailed one can't be
/// read back: this one replaces it.
pub async fn store(session: Session) -> laravel::Result<Redirect> {
    let Some(email) = session.get::<String>(EMAIL) else {
        return Ok(Redirect::to("/login"));
    };

    match login_codes::issue(&email).await? {
        Some(code) => reveal("code.label", &code)?,
        None => explain("code.label", "dev_toolbar.unknown_email")?,
    }

    Ok(Redirect::to("/login/code"))
}
