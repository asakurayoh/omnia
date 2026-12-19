use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Locale, Setting, SettingPolicy};

#[laravel::input]
#[validate(authorize(SettingPolicy::update))]
pub struct UpdateGeneralSettings {
    #[validate(invalid = "errors.invalid")]
    locale: Locale,
}

pub async fn update(Valid(form): Valid<UpdateGeneralSettings>) -> laravel::Result<Redirect> {
    let mut settings = Setting::current().await?;
    update!(settings { locale: form.locale }).await?;

    Ok(Redirect::to("/settings"))
}
