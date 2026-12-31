use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::home;
use crate::models::{Installation, User};
use crate::support::locale::Locale;

pub async fn create() -> laravel::Result<Page> {
    abort_when_done().await?;
    head::merge(Head::new().title(lang::get!("Set up Omnia")));

    Ok(inertia::render("Setup", ()))
}

#[laravel::input]
#[validate(anyone)]
pub struct Setup {
    /// A `Password` stays out of the logs and of the old input.
    #[validate(required.message("Fill in this field."))]
    token: Password,
    #[validate(required.message("Choose a language."), invalid = "Choose a language.")]
    language: Locale,
    #[validate(
        required.message("Fill in this field."),
        max_length(255).message("This text is too long.")
    )]
    name: String,
    /// Not `rules::email`: Laravel skips it while the language is missing, so the errors would come in two times.
    #[transform(lowercase)]
    #[validate(
        bail,
        required.message("Fill in this field."),
        max_length(255).message("This text is too long."),
        email.message("This address is not valid.")
    )]
    email: String,
}

pub async fn store(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    abort_when_done().await?;
    let form = request.validate::<Setup>().await?;

    let installed = actions::setup::install(form.token.as_ref().trim(), form.language, &form.name, &form.email).await?;
    let Some(superadmin) = installed else {
        invalid!(token => lang::get!("This token doesn't work. Show it again with the command."));
    };
    auth.login(&superadmin).await?;

    Ok(redirect!(home::show))
}

async fn abort_when_done() -> laravel::Result<()> {
    if Installation::current().await?.is_installed() {
        return Err(laravel::abort(404));
    }

    Ok(())
}
