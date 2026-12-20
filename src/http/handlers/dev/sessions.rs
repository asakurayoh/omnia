use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::security_log::{self, Method};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct SignInAs {
    user: u64,
}

/// Sign in as any user, skipping Google and the emailed code.
pub async fn store(auth: Auth<User>, form: ValidRequest<SignInAs>) -> laravel::Result<Redirect> {
    let user = User::find_or_fail(form.user).await?;
    security_log::signed_in(&user, Method::DevToolbar, form.request().ip()).await?;
    auth.login(&user).await?;

    Ok(Redirect::to("/"))
}
