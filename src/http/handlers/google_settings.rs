use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::google_credentials;
use crate::models::{Setting, SettingPolicy, User};
use crate::support::toast;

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
    let configured = google_credentials::configure(
        form.client_id.as_deref().unwrap_or_default(),
        form.client_secret.as_deref(),
        form.domain.as_deref(),
    )
    .await?;

    if let Err(rejected) = configured {
        invalid!(rejected.field() => rejected.message());
    }

    toast::success("settings.google_saved")?;

    Ok(Redirect::to("/settings"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(SettingPolicy::update, ()).await?;

    Setting::current().await?.forget_google().await?;

    toast::success("settings.google_turned_off")?;

    Ok(Redirect::to("/settings"))
}
