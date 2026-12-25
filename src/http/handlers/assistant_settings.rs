use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Setting, SettingPolicy};
use crate::support::toast;

#[laravel::input]
#[validate(authorize(SettingPolicy::update))]
pub struct UpdateAssistantSettings {
    enabled: bool,
}

/// Turning assistants off keeps their connections, which work again once they're back on.
pub async fn update(Valid(form): Valid<UpdateAssistantSettings>) -> laravel::Result<Redirect> {
    let mut settings = Setting::current().await?;
    update!(settings {
        assistants_enabled: form.enabled
    })
    .await?;

    toast::success(if form.enabled {
        "settings.assistants_enabled"
    } else {
        "settings.assistants_disabled"
    })?;

    Ok(Redirect::to("/settings"))
}
