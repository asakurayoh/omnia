use laravel::prelude::*;

use crate::actions::setup;
use crate::http::handlers::dev::reveal;
use crate::support::codes;

/// A new setup token, shown in the toolbar, while setup is still to do.
pub async fn store() -> laravel::Result<Redirect> {
    if setup::completed().await? {
        return Ok(Redirect::to("/login"));
    }

    reveal("setup.token", &codes::grouped(&setup::new_token().await?))?;

    Ok(Redirect::to("/setup"))
}
