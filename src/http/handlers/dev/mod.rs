//! The dev toolbar's shortcuts, for testing the application quickly. Their routes only exist locally (`DevToolbar::enabled`).

use std::net::IpAddr;

use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::security_log::{self, Method};
use crate::models::User;

pub mod activity_logs;
pub mod demo_data;
pub mod google_settings;
pub mod locale;
pub mod login_codes;
pub mod mail_previews;
pub mod resets;
pub mod sessions;
pub mod setup_tokens;

/// Show `value` in the toolbar's dialog on the next page, under the translated `title`.
fn reveal(title: &str, value: &str) -> laravel::Result<()> {
    inertia::flash("devToolbar", json!({ "title": title, "value": value }))
}

/// Show the translated `message` in the toolbar's dialog on the next page, under the translated `title`.
fn explain(title: &str, message: &str) -> laravel::Result<()> {
    inertia::flash("devToolbar", json!({ "title": title, "message": message }))
}

/// Sign in as `user` from `ip`, skipping Google and the emailed code, and go home.
async fn sign_in(auth: &Auth<User>, user: &User, ip: IpAddr) -> laravel::Result<Redirect> {
    security_log::signed_in(user, Method::DevToolbar, ip).await?;
    auth.login(user).await?;

    Ok(Redirect::to("/"))
}
