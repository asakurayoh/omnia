use laravel::auth::Auth;
use laravel::prelude::*;

use crate::actions;
use crate::models::User;
use crate::support::addresses::PROFILE;

/// The name of Laravel's cookie for "Stay signed in".
const REMEMBER_COOKIE: &str = "remember_web";

/// Sign out of every device but this one.
pub async fn destroy(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let user: User = request.user().await?.ok_or_else(|| laravel::abort(401))?;
    let user = actions::sessions::end_others(&user, &request.session()?.id()).await?;

    // The cookies of every device just stopped working, so this one gets a new one if it had one...
    auth.login(&user)
        .remember(request.cookie(REMEMBER_COOKIE).is_some())
        .await?;

    Ok(Redirect::to(PROFILE.path()))
}
