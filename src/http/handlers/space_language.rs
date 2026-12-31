//! The choice of the language of a space, which its first manager confirms.

use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use tenancy::prelude::*;

use crate::actions::spaces;
use crate::models::{Space, User};
use crate::support::addresses::SPACE_LANGUAGE;
use crate::support::locale::Locale;

pub async fn edit(space: Current<Space>) -> Response {
    if space.language_confirmed {
        return Redirect::to(space.path()).into_response();
    }
    head::merge(Head::new().title(lang::get!("Language of the space")));

    inertia::render(
        "Spaces/Language",
        props! { language => space.language, action => SPACE_LANGUAGE.in_space(&space) },
    )
    .into_response()
}

#[laravel::input]
#[validate(authenticated)]
pub struct LanguageForm {
    #[validate(required.message("Choose a language."), invalid = "Choose a language.")]
    language: Locale,
}

pub async fn update(
    user: Authenticated<User>,
    space: Current<Space>,
    Valid(form): Valid<LanguageForm>,
) -> laravel::Result<Redirect> {
    if !spaces::confirm_language(&user, &space, form.language).await? {
        inertia::flash(
            "toast",
            lang::get!("Another manager already chose the language. You can change it in the settings."),
        )?;
    }

    Ok(Redirect::to(space.path()))
}
