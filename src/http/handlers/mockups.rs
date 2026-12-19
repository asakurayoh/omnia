//! Temporary pages with fake data, to review the design before the features exist.
//! Replaced by the real handlers as each feature lands.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::mail::LoginCode;
use laravel::model::update;

use crate::models::{Locale, Setting};

#[laravel::query]
pub struct Preview {
    #[default = true]
    pub google: bool,
    #[default = true]
    pub code: bool,
    #[default = 42]
    pub wait: u32,
}

#[laravel::input]
pub struct SetupForm {
    pub locale: String,
    pub email: String,
}

pub async fn setup(session: Session) -> Page {
    inertia::render(
        "Setup/Create",
        props! { completedEmail => session.get::<String>("mockup.completed_email") },
    )
}

pub async fn store_setup(request: Request) -> laravel::Result<Redirect> {
    let input: SetupForm = request.parse()?;
    let mut settings = Setting::current().await?;
    let locale = if input.locale == "fr" { Locale::Fr } else { Locale::En };
    update!(settings { locale }).await?;
    request.session()?.flash("mockup.completed_email", input.email);

    Ok(Redirect::to("/setup"))
}

pub async fn login(Query(preview): Query<Preview>) -> Page {
    inertia::render(
        "Auth/Login",
        props! {
            googleEnabled => preview.google,
            codeEnabled => preview.code,
            email => None::<String>,
        },
    )
}

pub async fn verify_code(Query(preview): Query<Preview>) -> Page {
    inertia::render(
        "Auth/VerifyCode",
        props! {
            email => "ada@example.com",
            expiresInMinutes => 10,
            resendIn => preview.wait,
        },
    )
}

pub async fn send_code() -> Redirect {
    Redirect::to("/login/code?wait=60")
}

pub async fn dashboard() -> Page {
    inertia::render("Dashboard", ())
}

pub async fn settings(Query(preview): Query<Preview>) -> laravel::Result<Page> {
    let settings = Setting::current().await?;

    Ok(inertia::render(
        "Settings/Edit",
        props! {
            locale => settings.locale,
            google => props! {
                clientId => preview.google.then_some("123456789-abc.apps.googleusercontent.com"),
                hasSecret => preview.google,
                domain => None::<String>,
                callbackUrl => format!("{}/auth/google/callback", laravel::config().app.url),
            },
        },
    ))
}

pub async fn login_code_mail() -> laravel::Result<LoginCode> {
    let settings = Setting::current().await?;

    Ok(LoginCode::new("K7RX4M", settings.locale))
}
