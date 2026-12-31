use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::sign_in;
use crate::models::{SignInRequest, User};

/// Replace the code that this browser waits for, and show it. The code is missing when no account has the address.
pub async fn store(session: Session) -> laravel::Result<Json<Value>> {
    let request = SignInRequest::of(&session).await?.ok_or_else(|| laravel::abort(404))?;
    let code = match User::find_by_email(&request.email).await? {
        Some(user) => sign_in::replace_code(&user).await?,
        None => None,
    };

    Ok(Json(json!({ "code": code })))
}
