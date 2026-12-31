use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;

use crate::models::User;
use crate::support::addresses::SIGN_IN;

/// Sign out of this browser. The person's other devices stay signed in.
pub async fn store(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout_current_device().await?;
    inertia::clear_history()?;

    Ok(Redirect::to(SIGN_IN.path()))
}
