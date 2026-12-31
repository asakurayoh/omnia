use laravel::auth::Auth;
use laravel::inertia::{self, Page};
use laravel::lang;
use laravel::prelude::*;

use crate::actions::email_changes;
use crate::http::handlers::email_links::{self, FollowLink, Link};
use crate::models::User;
use crate::support::addresses::UNDO_EMAIL;

pub async fn create(Query(link): Query<Link>, session: Session) -> laravel::Result<Page> {
    let change = email_changes::to_undo(&link.token).await?;
    let title = lang::get!("Undo the change of address");

    Ok(email_links::page(
        "undo",
        &title,
        &session,
        &link.token,
        change.map(|change| change.old_email),
    ))
}

pub async fn store(auth: Auth<User>, session: Session, Valid(link): Valid<FollowLink>) -> laravel::Result<Redirect> {
    let signed_in = auth.id().await?;
    let restored = email_changes::undo(link.token()).await?;

    // The session of this browser is over too, when it is the same account...
    if restored.as_ref().is_some_and(|user| signed_in == Some(user.id)) {
        auth.logout_current_device().await?;
        inertia::clear_history()?;
    }

    Ok(email_links::redirect(&UNDO_EMAIL, &session, restored.is_some()))
}
