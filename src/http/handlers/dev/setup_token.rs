use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::setup;
use crate::models::Installation;

/// Show the token that the setup asks for, the same one until it is used.
pub async fn store() -> laravel::Result<Json<Value>> {
    show(false).await
}

/// Replace the token: the previous one stops working.
pub async fn update() -> laravel::Result<Json<Value>> {
    show(true).await
}

async fn show(replace: bool) -> laravel::Result<Json<Value>> {
    laravel::abort_if(Installation::current().await?.is_installed(), 404)?;

    Ok(Json(json!({ "token": setup::token(replace).await? })))
}
