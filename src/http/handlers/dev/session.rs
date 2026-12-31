use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct SignInAs {
    user_id: u64,
}

/// Sign in as anyone, without a code.
pub async fn store(auth: Auth<User>, Valid(form): Valid<SignInAs>) -> laravel::Result<StatusCode> {
    let user = User::find_or_fail(form.user_id).await?;
    auth.login(&user).await?;

    Ok(StatusCode::NO_CONTENT)
}
