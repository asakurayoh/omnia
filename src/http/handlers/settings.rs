use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Setting, SettingPolicy, User};

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SettingPolicy::update, ()).await?;

    let settings = Setting::current().await?;

    Ok(inertia::render(
        "Settings/Edit",
        props! {
            locale => settings.locale,
            google => props! {
                clientId => settings.google_client_id.clone(),
                hasSecret => settings.google_client_secret.is_some(),
                domain => settings.google_domain.clone(),
                callbackUrl => Setting::google_callback_url(),
            },
            assistantsEnabled => settings.assistants_enabled,
        },
    ))
}
