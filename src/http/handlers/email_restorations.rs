use laravel::auth::Auth;
use laravel::inertia::Page;
use laravel::lang;
use laravel::prelude::*;

use crate::actions::email_changes;
use crate::http::handlers::email_links::{self, FollowLink, Link, LinkResult};
use crate::models::User;
use crate::support::addresses::UNDO_EMAIL;

pub async fn create(Query(link): Query<Link>, session: Session) -> laravel::Result<Page> {
    let title = lang::get!("Undo the change of address");

    match email_changes::to_undo(&link.token).await? {
        Some(change) => email_links::form("undo", &title, &link.token, &change.old_email, change.user_id).await,
        None => Ok(email_links::result(&title, &session)),
    }
}

pub async fn store(auth: Auth<User>, session: Session, Valid(link): Valid<FollowLink>) -> laravel::Result<Redirect> {
    // Read before the sessions end...
    auth.user().await?;
    let restored = email_changes::undo(link.token()).await?;
    if let Some(user) = &restored {
        email_links::sign_out(&auth, user).await?;
    }

    Ok(email_links::redirect(
        &UNDO_EMAIL,
        &session,
        restored.map(|_| LinkResult::Restored),
    ))
}
