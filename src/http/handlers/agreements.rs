//! Where the email about a manager leads: they accept or refuse there. Opening it changes nothing, and nobody else sees
//! it.

use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::str::Ulid;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tenancy::prelude::*;

use crate::actions::memberships::manager_requests;
use crate::http::handlers::departure;
use crate::models::{ManagerChange, ManagerRequest, Space, User};
use crate::support::addresses::{AGREEMENT, MEMBERS};

#[derive(Deserialize)]
pub struct AgreementParams {
    request: Ulid,
}

/// What the person can do with the request.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum State {
    Ready,
    WaitsForSuperadmin,
    Over,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<AgreementParams>,
) -> laravel::Result<Page> {
    let Some(request) = manager_requests::find(&user, &space, params.request).await? else {
        return Err(laravel::abort(404));
    };
    let state = state(&request);
    head::merge(Head::new().title(lang::get!("Request about you")));

    Ok(inertia::render(
        "Spaces/Agreement",
        props! {
            state => state,
            space => &space.name,
            request => json!({
                "asker": request.asker.name,
                "change": request.change,
                "expiresAt": request.expires_at,
            }),
            answer => AGREEMENT.in_space_with(&space, request.id),
        },
    ))
}

fn state(request: &ManagerRequest) -> State {
    if request.closed_at.is_some() {
        State::Over
    } else if request.waits_for_superadmin() {
        State::WaitsForSuperadmin
    } else {
        State::Ready
    }
}

/// Accept.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<AgreementParams>,
) -> laravel::Result<Redirect> {
    let change = match manager_requests::accept(&user, &space, params.request).await? {
        Ok(change) => change,
        Err(refused) => {
            inertia::flash("toast", refused.explain())?;
            return Ok(Redirect::to(AGREEMENT.in_space_with(&space, params.request)));
        }
    };
    if change == ManagerChange::Removal {
        return departure::left(&space).await;
    }
    inertia::flash("toast", lang::get!("Your role was changed."))?;

    Ok(Redirect::to(space.path()))
}

/// Refuse.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<AgreementParams>,
) -> laravel::Result<Redirect> {
    if let Err(refused) = manager_requests::refuse(&user, &space, params.request).await? {
        inertia::flash("toast", refused.explain())?;
        return Ok(Redirect::to(AGREEMENT.in_space_with(&space, params.request)));
    }
    inertia::flash("toast", lang::get!("You refused the request."))?;

    Ok(Redirect::to(MEMBERS.in_space(&space)))
}
