//! The dev toolbar's shortcuts, for testing the application quickly. Their routes only exist locally (`DevToolbar::enabled`).

use laravel::inertia;
use serde_json::json;

pub mod activity_logs;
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
