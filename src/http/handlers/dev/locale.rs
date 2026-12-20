use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Locale, Setting};

#[laravel::input]
#[validate(anyone)]
pub struct UpdateLocale {
    #[validate(invalid = "errors.invalid")]
    locale: Locale,
}

pub async fn update(Valid(form): Valid<UpdateLocale>) -> laravel::Result<Redirect> {
    let mut settings = Setting::current().await?;
    update!(settings { locale: form.locale }).await?;

    Ok(Redirect::back())
}
