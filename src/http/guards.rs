use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::actions::assistant_authorizations;
use crate::actions::assistants;
use crate::models::{Assistant, User};

/// Signs in the user of an AI assistant from its access token, which only the `Authorization` header holds. The
/// handler gets the [`Assistant`] from the request's extensions.
#[singleton]
pub struct AssistantTokens;

impl RequestGuard for AssistantTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let token = request.bearer_token();
        let assistant = match &token {
            Some(token) => assistants::authenticate(token).await?,
            None => None,
        };
        let Some(assistant) = assistant else {
            return Err(laravel::abort(401).with_header("www-authenticate", challenge(token.is_some())));
        };
        let user = User::clone(&assistant.user);
        request.extensions_mut().insert::<Assistant>(assistant);

        Ok(Some(user))
    }
}

/// Tells the assistant where to find how to get a token, and whether it sent one that no longer works.
fn challenge(sent_token: bool) -> String {
    let error = if sent_token { r#"error="invalid_token", "# } else { "" };

    format!(
        r#"Bearer {error}resource_metadata="{}/.well-known/oauth-protected-resource/mcp", scope="{}""#,
        assistant_authorizations::issuer(),
        assistants::scope(true),
    )
}
