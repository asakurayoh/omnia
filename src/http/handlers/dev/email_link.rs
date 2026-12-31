use laravel::prelude::*;
use serde_json::{Value, json};

use crate::support::mailpit;

/// The latest link received by email. It is missing when no recent email has one.
pub async fn show() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "url": mailpit::latest_link().await? })))
}
