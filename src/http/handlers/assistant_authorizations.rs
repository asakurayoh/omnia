//! The page where a user approves an AI assistant, or not. Its address holds the assistant's request, checked when the
//! page opens and again when it's answered.

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::actions::assistant_authorizations::{AuthorizationRequest, Refused};
use crate::actions::assistants;
use crate::models::User;

/// Requests per user, since each one makes Omnia open an address that someone else chose.
const REQUESTS: Limit = Limit::per_minute(20);

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(asked): Query<AuthorizationRequest>,
    request: Request,
) -> laravel::Result<Response> {
    limit(&user).await?;

    match asked.check().await {
        Ok(authorization) => Ok(inertia::render(
            "Assistants/Authorize",
            props! {
                name => authorization.client.name.clone(),
                site => authorization.site(),
                action => request.full_url(),
            },
        )
        .into_response()
        // Another site could otherwise show it under its own page, and take the click on Connect.
        .with_header("x-frame-options", "DENY")),
        Err(refused) => refuse(refused),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAssistantAuthorization {
    /// Without it, the user goes back without giving any access.
    #[serde(default)]
    approved: bool,
    #[serde(default)]
    can_write: bool,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Query(asked): Query<AuthorizationRequest>,
    input: ValidRequest<StoreAssistantAuthorization>,
) -> laravel::Result<Response> {
    limit(&user).await?;

    let (form, request) = input.into_parts();
    let authorization = match asked.check().await {
        Ok(authorization) => authorization,
        Err(refused) => return refuse(refused),
    };
    if !form.approved {
        return leave(authorization.cancelled());
    }

    match assistants::approve(&user, &authorization, form.can_write).await? {
        Some(code) => leave(authorization.approved(&code)),
        // The user changed meanwhile: the page asks again, or asks them to sign in.
        None => Ok(Redirect::to(request.full_url()).into_response()),
    }
}

async fn limit(user: &User) -> laravel::Result<()> {
    rate_limit::attempt(&format!("assistant-authorizations:{}", user.id), REQUESTS).await??;

    Ok(())
}

/// To another site: a page of Omnia can only be left with a full visit.
fn leave(address: String) -> laravel::Result<Response> {
    Ok(inertia::location(address)?.into_response())
}

fn refuse(refused: Refused) -> laravel::Result<Response> {
    match refused {
        Refused::Stay(problem) => Ok(
            inertia::render("Assistants/Authorize", props! { problem => problem.message() })
                .with_status(StatusCode::BAD_REQUEST)
                .into_response(),
        ),
        Refused::GoBack(address) => leave(address),
    }
}
