use laravel::model::update;
use laravel::prelude::*;

use crate::actions::google_credentials;
use crate::models::Setting;

/// Save a made-up Google client without asking Google, so the login page offers Google sign-in.
pub async fn update() -> laravel::Result<Redirect> {
    let mut settings = Setting::current().await?;
    update!(settings {
        google_client_id: "omnia-dev.apps.googleusercontent.com",
        google_client_secret: "omnia-dev-secret",
        google_domain: None,
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy() -> laravel::Result<Redirect> {
    google_credentials::forget().await?;

    Ok(Redirect::back())
}
