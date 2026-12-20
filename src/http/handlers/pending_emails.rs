use laravel::prelude::*;

use crate::actions::email_changes;
use crate::models::User;
use crate::support::toast;

/// Cancel the email change waiting for confirmation: its link stops working.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    email_changes::cancel(&user).await?;

    toast::success("profile.change_cancelled")?;

    Ok(Redirect::to("/profile"))
}
