//! What an AI assistant reads to learn how to connect: every address it needs starts here.

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::assistant_authorizations::{issuer, resource};
use crate::actions::assistants::scope;
use crate::app::NAME;

pub async fn protected_resource() -> Json<Value> {
    Json(json!({
        "resource": resource(),
        "resource_name": NAME,
        "authorization_servers": [issuer()],
        "scopes_supported": scopes(),
        "bearer_methods_supported": ["header"],
    }))
}

pub async fn authorization_server() -> Json<Value> {
    let issuer = issuer();

    Json(json!({
        "authorization_endpoint": format!("{issuer}/oauth/authorize"),
        "token_endpoint": format!("{issuer}/oauth/token"),
        "issuer": issuer,
        "response_types_supported": ["code"],
        "response_modes_supported": ["query"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "client_id_metadata_document_supported": true,
        "authorization_response_iss_parameter_supported": true,
        "scopes_supported": scopes(),
    }))
}

fn scopes() -> Vec<&'static str> {
    scope(true).split(' ').collect()
}
