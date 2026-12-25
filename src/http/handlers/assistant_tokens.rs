use laravel::http::header::CACHE_CONTROL;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::assistant_authorizations::is_resource;
use crate::actions::assistants::{self, Exchange};

/// What an assistant sends for its tokens, as OAuth names it.
#[laravel::input]
#[validate(anyone)]
pub struct StoreAssistantToken {
    grant_type: Option<String>,
    client_id: Option<String>,
    resource: Option<String>,
    code: Option<String>,
    redirect_uri: Option<String>,
    code_verifier: Option<String>,
    refresh_token: Option<String>,
}

/// New tokens for a code that a user approved, or for a refresh token.
pub async fn store(Valid(form): Valid<StoreAssistantToken>) -> laravel::Result<Response> {
    let Some(client_id) = form.client_id.as_deref() else {
        return Ok(refuse("invalid_request"));
    };
    // OAuth 2.1 leaves it out of some renewals, whose tokens were for the MCP server already.
    let is_for_another = form.resource.as_deref().is_some_and(|resource| !is_resource(resource));
    if is_for_another {
        return Ok(refuse("invalid_target"));
    }

    let tokens = match form.grant_type.as_deref() {
        Some("authorization_code") => {
            if form.resource.is_none() {
                return Ok(refuse("invalid_target"));
            }
            let (Some(code), Some(redirect_uri), Some(code_verifier)) =
                (&form.code, &form.redirect_uri, &form.code_verifier)
            else {
                return Ok(refuse("invalid_request"));
            };

            assistants::connect(Exchange {
                code,
                client_id,
                redirect_uri,
                code_verifier,
            })
            .await?
        }
        Some("refresh_token") => {
            let Some(refresh_token) = &form.refresh_token else {
                return Ok(refuse("invalid_request"));
            };

            assistants::renew(refresh_token, client_id).await?
        }
        _ => return Ok(refuse("unsupported_grant_type")),
    };

    Ok(match tokens {
        Ok(tokens) => Json(tokens).into_response().with_header(CACHE_CONTROL, "no-store"),
        Err(_) => refuse("invalid_grant"),
    })
}

fn refuse(error: &str) -> Response {
    Json(json!({ "error": error }))
        .into_response()
        .with_status(StatusCode::BAD_REQUEST)
        .with_header(CACHE_CONTROL, "no-store")
}
