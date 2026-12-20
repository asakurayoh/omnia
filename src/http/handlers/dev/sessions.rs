use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct SignInAs {
    user: u64,
}

/// Sign in as any user, skipping Google and the emailed code.
pub async fn store(auth: Auth<User>, Valid(form): Valid<SignInAs>) -> laravel::Result<Redirect> {
    let user = User::find_or_fail(form.user).await?;
    auth.login(&user).await?;

    Ok(Redirect::to("/"))
}
