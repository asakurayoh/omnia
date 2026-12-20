use laravel::auth::Auth;
use laravel::prelude::*;

use crate::actions::google_sign_in::{self, Rejected};
use crate::http::handlers::collection;
use crate::models::User;

/// Send the user to Google's account chooser.
pub async fn create() -> laravel::Result<Redirect> {
    google_sign_in::redirect().await
}

/// Google sends the user back here once they picked an account.
pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let user = match google_sign_in::user(request.ip()).await? {
        Ok(user) => user,
        Err(Rejected::Denied) => return Ok(Redirect::to("/login")),
        Err(Rejected::WrongDomain) => return Ok(refused("errors.google_domain")),
        Err(Rejected::UnknownAccount) => return Ok(refused("errors.google_unknown")),
    };

    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(collection::show, ()))
}

fn refused(reason: &str) -> Redirect {
    Redirect::to("/login").with("status", reason)
}
