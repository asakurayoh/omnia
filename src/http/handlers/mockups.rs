//! Temporary pages with fake data, to review the design before the features exist.
//! Replaced by the real handlers as each feature lands.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::mail::LoginCode;

#[laravel::query]
pub struct Preview {
    #[default = true]
    pub google: bool,
    #[default = true]
    pub code: bool,
    #[default]
    pub lang: String,
    #[default = 42]
    pub wait: u32,
}

impl Preview {
    /// `?lang=fr` wins; otherwise the language picked in the setup mockup.
    pub fn locale(&self, session: Option<&Session>) -> &'static str {
        let picked = session.and_then(|session| session.get::<String>("mockup.locale"));
        let lang = if self.lang.is_empty() {
            picked.unwrap_or_default()
        } else {
            self.lang.clone()
        };

        if lang == "fr" { "fr" } else { "en" }
    }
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
    let session = request.session()?;
    session.put("mockup.locale", input.locale);
    session.flash("mockup.completed_email", input.email);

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

pub async fn settings(session: Session, Query(preview): Query<Preview>) -> Page {
    inertia::render(
        "Settings/Edit",
        props! {
            locale => preview.locale(Some(&session)),
            google => props! {
                clientId => preview.google.then_some("123456789-abc.apps.googleusercontent.com"),
                hasSecret => preview.google,
                domain => None::<String>,
                callbackUrl => format!("{}/auth/google/callback", laravel::config().app.url),
            },
        },
    )
}

pub async fn login_code_mail(session: Session, Query(preview): Query<Preview>) -> LoginCode {
    LoginCode::new("K7RX4M", preview.locale(Some(&session)))
}
