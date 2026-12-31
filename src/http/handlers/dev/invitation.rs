use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::memberships::invitations;

/// Make the latest invitation expire. The address is missing when none waits.
pub async fn destroy() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "email": invitations::expire_latest().await? })))
}
