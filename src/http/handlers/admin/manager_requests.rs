//! The requests about managers who refused, or didn't answer within 7 days.

use laravel::auth::Authenticated;
use laravel::lang;
use laravel::prelude::*;
use laravel::str::Ulid;
use serde::Deserialize;

use crate::actions::memberships::manager_requests::{self, Refused};
use crate::http::handlers::admin::back_to;
use crate::models::{Space, User};

#[derive(Deserialize)]
pub struct RequestParams {
    request: Ulid,
}

/// Make the change that was asked for.
pub async fn store(
    user: Authenticated<User>,
    space: Space,
    Params(params): Params<RequestParams>,
) -> laravel::Result<Redirect> {
    let approved = manager_requests::approve(&user, &space, params.request).await?;

    done(&space, approved, lang::get!("The request was accepted."))
}

/// Leave the manager in place.
pub async fn destroy(
    user: Authenticated<User>,
    space: Space,
    Params(params): Params<RequestParams>,
) -> laravel::Result<Redirect> {
    let rejected = manager_requests::reject(&user, &space, params.request).await?;

    done(&space, rejected, lang::get!("The request was refused."))
}

fn done(space: &Space, result: Result<(), Refused>, message: String) -> laravel::Result<Redirect> {
    back_to(space, result.err().map_or(message, |refused| refused.explain()))
}
