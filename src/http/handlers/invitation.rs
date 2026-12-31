//! The page of a link that invites someone to a space. Opening it changes nothing: programs that check emails open links.

use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::actions::memberships::invitations::{self, Opened};
use crate::http::handlers::email_links::Link;
use crate::models::{SpaceState, User};
use crate::support::addresses::{INVITATION, INVITATION_SESSION};
use crate::support::tokens;

/// Where the session keeps the hash of the token, so that one can sign in or out before accepting.
const SESSION_KEY: &str = "invitation";

/// What the person can do with the link.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum State {
    /// Give their name, which creates their account.
    New,
    /// Sign in to the account of the address.
    SignIn,
    /// Accept.
    Ready,
    /// Sign out: the invitation is for someone else.
    OtherAccount,
    Closed,
    Reserved,
    Invalid,
}

pub async fn show(Query(link): Query<Link>, auth: Auth<User>, session: Session) -> laravel::Result<Response> {
    if !link.token.is_empty() {
        session.put(SESSION_KEY, tokens::hash(&link.token));
        return Ok(Redirect::to(INVITATION).into_response());
    }

    let user = auth.user().await?;
    let opened = opened(&session).await?;
    let state = match &opened {
        Some(opened) => state(opened, user.as_ref()).await?,
        None => State::Invalid,
    };
    let title = match &opened {
        Some(Opened { space, .. }) => {
            lang::set_locale(space.language.code());
            lang::get!("Join “:space”", space = space.name)
        }
        None => {
            session.forget(SESSION_KEY);
            lang::get!("This link doesn't work")
        }
    };
    head::merge(Head::new().title(title.as_str()));

    let page = inertia::render(
        "Invitation",
        props! {
            state => state,
            title => title,
            invitation => opened.map(|Opened { invitation, space, inviter }| json!({
                "id": invitation.id,
                "email": invitation.email,
                "role": invitation.role,
                "space": space.name,
                "inviter": inviter,
            })),
            links => json!({ "accept": INVITATION, "session": INVITATION_SESSION }),
        },
    );
    Ok(page.into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct Acceptance {
    #[serde(default)]
    pub invitation: String,
    #[validate(
        max_length(255).message("This text is too long."),
        not_regex(r"\p{Cc}").message("This text must fit on one line.")
    )]
    name: Option<String>,
}

pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let session = request.session()?;
    let Some(opened) = opened(session).await? else {
        return Ok(Redirect::to(INVITATION));
    };
    lang::set_locale(opened.space.language.code());
    let form = request.validate::<Acceptance>().await?;
    if !opened.is(&form.invitation) {
        return Ok(Redirect::to(INVITATION));
    }
    let hash = hash(session);

    let accepted = match auth.user().await? {
        Some(user) => invitations::accept(&user, &hash).await?,
        None => {
            let Some(name) = form.name.filter(|name| !name.trim().is_empty()) else {
                invalid!(name => lang::get!("Fill in this field."));
            };
            invitations::accept_as_new(&name, &hash).await?
        }
    };
    // The page itself says why nothing happened...
    let Ok((space, user)) = accepted else {
        return Ok(Redirect::to(INVITATION));
    };

    session.forget(SESSION_KEY);
    if auth.id().await?.is_none() {
        auth.login(&user).await?;
    }

    Ok(Redirect::to(format!("/{}", space.address)))
}

/// The invitation whose link this browser opened, if it still works.
pub async fn opened(session: &Session) -> laravel::Result<Option<Opened>> {
    invitations::find(&hash(session)).await
}

/// Keep the invitation in a session that was just emptied.
pub fn keep(session: &Session, hash: &str) {
    session.put(SESSION_KEY, hash);
}

/// Empty when no link was opened: no invitation has that hash.
pub fn hash(session: &Session) -> String {
    session.get(SESSION_KEY).unwrap_or_default()
}

async fn state(Opened { invitation, space, .. }: &Opened, user: Option<&User>) -> laravel::Result<State> {
    Ok(match user {
        _ if space.state == SpaceState::Closed => State::Closed,
        Some(user) if user.email == invitation.email => State::Ready,
        Some(_) => State::OtherAccount,
        None if User::find_by_email(&invitation.email).await?.is_some() => State::SignIn,
        None if invitations::is_reserved(&invitation.email).await? => State::Reserved,
        None => State::New,
    })
}
