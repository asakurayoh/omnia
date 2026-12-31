use laravel::auth::Auth;
use laravel::prelude::*;

use crate::actions::developer;
use crate::models::User;

pub async fn store(auth: Auth<User>) -> laravel::Result<StatusCode> {
    // Before the account disappears...
    auth.logout_current_device().await?;
    developer::use_demo_data().await?;

    Ok(StatusCode::NO_CONTENT)
}
