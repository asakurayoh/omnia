//! What the pages of the links sent by email share. Opening a link changes nothing: programs that check emails open them.

use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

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

/// Where the session tells, for one page, that the link worked.
const DONE: &str = "email_link_done";

/// The page of a link: a form to confirm while it works, or else what happened.
pub fn page(kind: &str, title: &str, session: &Session, token: &str, email: Option<String>) -> Page {
    head::merge(Head::new().title(title));

    match email {
        Some(email) => inertia::render(
            "Profile/EmailLink",
            props! { kind => kind, title => title, email => email, token => token },
        ),
        None => inertia::render(
            "Profile/EmailLinkResult",
            props! { kind => kind, done => session.get::<bool>(DONE).unwrap_or_default() },
        ),
    }
}

/// Lead to the result, at an address without the token.
pub fn redirect(address: &Address, session: &Session, done: bool) -> Redirect {
    session.flash(DONE, done);

    Redirect::to(address.path())
}
