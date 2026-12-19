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
    let mut settings = Setting::current().await?;

    let client_id = form.client_id.as_deref().unwrap_or_default();
    let domain = form.domain.as_deref();

    if !client_id.is_empty() && form.client_secret.is_none() && settings.google_client_secret.is_none() {
        invalid!(client_secret => "errors.required");
    }

    if domain.is_some_and(|domain| !is_domain(domain)) {
        invalid!(domain => "errors.domain_invalid");
    }

    settings
        .save_google(client_id, form.client_secret.as_deref(), domain)
        .await?;

    inertia::flash("toast", json!({ "type": "success", "message": "settings.saved" }))?;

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

/// A bare domain like `example.com`, not an address or a URL.
fn is_domain(domain: &str) -> bool {
    domain.contains('.')
        && domain
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-'))
}
