use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{Setting, SettingPolicy, User};

#[laravel::input]
#[validate(authorize(SettingPolicy::update))]
pub struct UpdateGoogleSettings {
    #[validate(max_length(255).message("errors.too_long"))]
    client_id: Option<String>,
    #[validate(max_length(255).message("errors.too_long"))]
    client_secret: Option<String>,
    #[transform(lowercase)]
    #[validate(max_length(255).message("errors.too_long"))]
    domain: Option<String>,
}

pub async fn update(Valid(form): Valid<UpdateGoogleSettings>) -> laravel::Result<Redirect> {
    let configured = Setting::current()
        .await?
        .configure_google(
            form.client_id.as_deref().unwrap_or_default(),
            form.client_secret.as_deref(),
            form.domain.as_deref(),
        )
        .await?;

    if let Err(rejected) = configured {
        invalid!(rejected.field() => rejected.message());
    }

    inertia::flash(
        "toast",
        json!({ "type": "success", "message": "settings.google_saved" }),
    )?;

    Ok(Redirect::to("/settings"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(SettingPolicy::update, ()).await?;

    Setting::current().await?.forget_google().await?;

    inertia::flash(
        "toast",
        json!({ "type": "success", "message": "settings.google_turned_off" }),
    )?;

    Ok(Redirect::to("/settings"))
}
