use laravel::prelude::*;

use crate::actions::language;
use crate::models::{Locale, SettingPolicy};

#[laravel::input]
#[validate(authorize(SettingPolicy::update))]
pub struct UpdateGeneralSettings {
    #[validate(invalid = "errors.invalid")]
    locale: Locale,
}

pub async fn update(Valid(form): Valid<UpdateGeneralSettings>) -> laravel::Result<Redirect> {
    language::change(form.locale).await?;

    Ok(Redirect::to("/settings"))
}
