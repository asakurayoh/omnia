use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use tenancy::prelude::*;

use crate::actions::spaces;
use crate::models::{Space, User};
use crate::rules;
use crate::support::addresses::SPACE_SETTINGS;
use crate::support::locale::Locale;

pub async fn edit(space: Current<Space>) -> Page {
    head::merge(Head::new().title(lang::get!("Settings")));

    inertia::render(
        "Spaces/Settings",
        props! {
            name => &space.name,
            address => space.path(),
            language => space.language,
            action => SPACE_SETTINGS.in_space(&space),
        },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct SettingsForm {
    #[validate(required.message("Fill in this field."), rules::OneLine)]
    name: String,
    #[validate(required.message("Choose a language."), invalid = "Choose a language.")]
    language: Locale,
}

pub async fn update(
    user: Authenticated<User>,
    space: Current<Space>,
    Valid(form): Valid<SettingsForm>,
) -> laravel::Result<Redirect> {
    spaces::adjust(&user, &space, form.name, form.language).await?;

    // The message and the address are in the language just chosen...
    lang::set_locale(form.language.code());
    inertia::flash("toast", lang::get!("The settings were saved."))?;

    Ok(Redirect::to(SPACE_SETTINGS.in_space(&space)))
}
