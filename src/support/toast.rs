//! Toasts shown on the next page. Their messages are translation keys, like every message from the server.

use laravel::inertia;
use serde_json::{Value, json};

/// A success toast with the translated `message`.
pub fn success(message: &str) -> laravel::Result<()> {
    flash(json!({ "type": "success", "message": message }))
}

/// A success toast with the translated `message`, whose `{name}` shows `name` in bold.
pub fn success_naming(message: &str, name: &str) -> laravel::Result<()> {
    flash(json!({ "type": "success", "message": message, "params": { "name": name } }))
}

fn flash(toast: Value) -> laravel::Result<()> {
    inertia::flash("toast", toast)
}
