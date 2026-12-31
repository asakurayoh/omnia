//! Signing in or out on the way to accepting an invitation.

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::{inertia, lang};

use crate::actions::sign_in;
use crate::http::handlers::invitation::{self, Acceptance};
use crate::models::{SignInRequest, User};
use crate::support::addresses::{INVITATION, SIGN_IN_CODE};

/// Send a sign-in code to the invited address. The code then leads back to the invitation.
pub async fn store(request: Request) -> laravel::Result<Redirect> {
    let session = request.session()?;
    let Some(opened) = invitation::opened(session).await? else {
        return Ok(Redirect::to(INVITATION));
    };
    if !opened.is(&request.validate::<Acceptance>().await?.invitation) {
        return Ok(Redirect::to(INVITATION));
    }

    match sign_in::request(&opened.invitation.email, &request.ip_network(), false).await? {
        Ok(sign_in) => session.put(SignInRequest::SESSION_KEY, sign_in.id),
        Err(too_soon) => {
            lang::set_locale(opened.space.language.code());
            invalid!(email => too_soon.explain());
        }
    }

    Ok(Redirect::to(SIGN_IN_CODE.path()))
}

/// Sign out of this browser, and come back to the invitation.
pub async fn destroy(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let hash = invitation::hash(&session);
    auth.logout_current_device().await?;
    inertia::clear_history()?;
    invitation::keep(&session, &hash);

    Ok(Redirect::to(INVITATION))
}
