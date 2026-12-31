use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::Installation;
use crate::support::addresses::ADMIN_INSTALLATION;
use crate::support::locale::Locale;

pub async fn edit() -> laravel::Result<Page> {
    let installation = Installation::current().await?;
    head::merge(Head::new().title(lang::get!("Installation settings")));

    Ok(inertia::render(
        "Admin/Installation",
        props! { name => installation.name, language => installation.language },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct InstallationForm {
    #[validate(
        required.message("Fill in this field."),
        max_length(255).message("This text is too long."),
        not_regex(r"[[:cntrl:]]").message("This text must fit on one line.")
    )]
    name: String,
    #[validate(required.message("Choose a language."), invalid = "Choose a language.")]
    language: Locale,
}

pub async fn update(Valid(form): Valid<InstallationForm>) -> laravel::Result<Redirect> {
    let mut installation = Installation::current().await?;
    update!(installation {
        name: form.name,
        language: form.language
    })
    .await?;

    // The message and the address are in the language just chosen...
    lang::set_locale(form.language.code());

    inertia::flash("toast", lang::get!("The settings were saved."))?;

    Ok(Redirect::to(ADMIN_INSTALLATION.path()))
}
