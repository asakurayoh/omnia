use laravel::inertia::Page;
use laravel::lang;
use laravel::prelude::*;

use crate::actions::email_changes;
use crate::http::handlers::email_links::{self, FollowLink, Link};
use crate::support::addresses::CONFIRM_EMAIL;

pub async fn create(Query(link): Query<Link>, session: Session) -> laravel::Result<Page> {
    let change = email_changes::to_confirm(&link.token).await?;
    let title = lang::get!("Confirm your new address");

    Ok(email_links::page(
        "confirm",
        &title,
        &session,
        &link.token,
        change.map(|change| change.new_email),
    ))
}

pub async fn store(session: Session, Valid(link): Valid<FollowLink>) -> laravel::Result<Redirect> {
    let confirmed = email_changes::confirm(link.token()).await?;

    Ok(email_links::redirect(&CONFIRM_EMAIL, &session, confirmed))
}
