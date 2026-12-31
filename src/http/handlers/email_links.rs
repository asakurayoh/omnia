//! What the pages of the links sent by email share. Opening a link changes nothing: programs that check emails open them.

use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::support::addresses::Address;

#[laravel::query]
pub struct Link {
    #[default]
    pub token: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct FollowLink {
    token: Option<String>,
}

impl FollowLink {
    /// Empty when it is missing: no link has that token.
    pub fn token(&self) -> &str {
        self.token.as_deref().unwrap_or_default()
    }
}

/// What a link did.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkResult {
    Changed,
    Restored,
}

/// Where the session keeps the result, for one page.
const RESULT: &str = "email_link_result";

/// The page of a link that works: it asks to confirm, for the account that it names.
pub async fn form(kind: &str, title: &str, token: &str, email: &str, user_id: u64) -> laravel::Result<Page> {
    let user = User::find_or_fail(user_id).await?;
    head::merge(Head::new().title(title));

    Ok(inertia::render(
        "Profile/EmailLink",
        props! { kind => kind, title => title, token => token, email => email, name => user.name },
    ))
}

/// What the link just did, or that it doesn't work.
pub fn result(title: &str, session: &Session) -> Page {
    head::merge(Head::new().title(title));

    inertia::render(
        "Profile/EmailLinkResult",
        props! { result => session.get::<LinkResult>(RESULT) },
    )
}

/// Lead to the result, at an address without the token.
pub fn redirect(address: &Address, session: &Session, result: Option<LinkResult>) -> Redirect {
    session.flash(RESULT, result);

    Redirect::to(address.path())
}

/// End the session of this browser when it belongs to an account that was just signed out everywhere.
pub async fn sign_out(auth: &Auth<User>, restored: &User) -> laravel::Result<()> {
    if auth.id().await? == Some(restored.id) {
        auth.logout_current_device().await?;
        inertia::clear_history()?;
    }

    Ok(())
}
