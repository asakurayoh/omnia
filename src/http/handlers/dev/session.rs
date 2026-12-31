use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::{SignInRequest, User};

#[laravel::input]
#[validate(anyone)]
pub struct SignInAs {
    user_id: u64,
}

/// Sign in as anyone, without a code.
pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<SignInAs>) -> laravel::Result<StatusCode> {
    let user = User::find_or_fail(form.user_id).await?;
    session.forget(SignInRequest::SESSION_KEY);
    auth.login(&user).await?;

    Ok(StatusCode::NO_CONTENT)
}
