use laravel::prelude::*;

use crate::actions::language;
use crate::models::Locale;

#[laravel::input]
#[validate(anyone)]
pub struct UpdateLocale {
    #[validate(invalid = "errors.invalid")]
    locale: Locale,
}

pub async fn update(Valid(form): Valid<UpdateLocale>) -> laravel::Result<Redirect> {
    language::change(form.locale).await?;

    Ok(Redirect::back())
}
