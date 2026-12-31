use laravel::auth::Auth;
use laravel::inertia::Page;
use laravel::lang;
use laravel::prelude::*;

use crate::actions::email_changes::{self, Confirmation};
use crate::http::handlers::email_links::{self, FollowLink, Link, LinkResult};
use crate::models::User;
use crate::support::addresses::CONFIRM_EMAIL;

pub async fn create(Query(link): Query<Link>, session: Session) -> laravel::Result<Page> {
    let title = lang::get!("Confirm your new address");

    match email_changes::to_confirm(&link.token).await? {
        Some(change) => email_links::form("confirm", &title, &link.token, &change.new_email, change.user_id).await,
        None => Ok(email_links::result(&title, &session)),
    }
}

pub async fn store(auth: Auth<User>, session: Session, Valid(link): Valid<FollowLink>) -> laravel::Result<Redirect> {
    // Read before the sessions may end...
    auth.user().await?;
    let result = match email_changes::confirm(link.token()).await? {
        Confirmation::Refused => None,
        Confirmation::Changed => Some(LinkResult::Changed),
        Confirmation::Restored(user) => {
            email_links::sign_out(&auth, &user).await?;
            Some(LinkResult::Restored)
        }
    };

    Ok(email_links::redirect(&CONFIRM_EMAIL, &session, result))
}
