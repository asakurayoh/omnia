use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::memberships::manager_requests;

/// Make the 7 days of the latest request about a manager pass. The name is missing when none waits for an answer.
pub async fn destroy() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "name": manager_requests::expire_latest().await? })))
}
