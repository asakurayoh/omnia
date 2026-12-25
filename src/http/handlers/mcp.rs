use laravel::prelude::*;

use crate::mcp;
use crate::models::User;

/// Answer a message of an AI assistant, for the user whose token it has.
pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    mcp::answer(user, request).await
}
