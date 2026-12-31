use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::lang;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::support::addresses::SIGN_IN_CODE;

/// Where the session keeps the ID of the request that its code belongs to.
pub const REQUEST_KEY: &str = "sign_in_request";

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    head::merge(Head::new().title(lang::get!("Sign in")));

    inertia::render("SignIn/Email", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct SignIn {
    #[transform(lowercase)]
    #[validate(
        bail,
        required.message("Fill in this field."),
        max_length(255).message("This text is too long."),
        email.message("This address is not valid.")
    )]
    email: String,
    #[serde(default)]
    remember: bool,
}

pub async fn store(request: Request) -> laravel::Result<Redirect> {
    let form = request.validate::<SignIn>().await?;

    match actions::sign_in::request(&form.email, &request.ip_network(), form.remember).await? {
        Ok(sign_in) => request.session()?.put(REQUEST_KEY, sign_in.id),
        Err(too_soon) => {
            let minutes = too_soon.wait.as_secs().div_ceil(60).max(1);
            invalid!(email => lang::choice!(
                minutes,
                "Too many requests. Try again in :count minute.",
                "Too many requests. Try again in :count minutes.",
            ));
        }
    }

    Ok(Redirect::to(SIGN_IN_CODE.path()))
}
