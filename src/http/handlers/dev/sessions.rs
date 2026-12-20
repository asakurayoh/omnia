use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::dev::sign_in;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct SignInAs {
    user: u64,
}

/// Sign in as any user, skipping Google and the emailed code.
pub async fn store(auth: Auth<User>, form: ValidRequest<SignInAs>) -> laravel::Result<Redirect> {
    let user = User::find_or_fail(form.user).await?;

    sign_in(&auth, &user, form.request().ip()).await
}
