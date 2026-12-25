use laravel::auth::Authenticate;
use laravel::http::middleware::{LimitBody, Throttle};
use laravel::prelude::*;

use crate::http::guards::AssistantTokens;
use crate::http::handlers::{assistant_tokens, mcp, oauth_metadata};
use crate::http::middleware::{attribute_activity, require_assistants};
use crate::mcp::LARGEST_MESSAGE_MEGABYTES;

/// What AI assistants call by themselves (see `docs/mcp.md`). These routes run outside the `web` group: an assistant has
/// a token, not a session.
pub fn routes(route: &mut Router) {
    route.middleware(require_assistants).group(|route| {
        for path in [
            "/.well-known/oauth-protected-resource",
            "/.well-known/oauth-protected-resource/mcp",
        ] {
            route.get(path, oauth_metadata::protected_resource);
        }
        route.get(
            "/.well-known/oauth-authorization-server",
            oauth_metadata::authorization_server,
        );
        route
            .post("/oauth/token", assistant_tokens::store)
            .middleware(Throttle::per_minute(60).bucket("assistant-tokens"));
        route.post("/mcp", mcp::store).middleware((
            LimitBody::megabytes(LARGEST_MESSAGE_MEGABYTES),
            Authenticate::via::<AssistantTokens>(),
            attribute_activity,
            Throttle::per_minute(120).bucket("assistants"),
        ));
    });
}
