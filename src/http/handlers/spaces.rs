use laravel::inertia::{self, Page, props};
use serde_json::json;
use tenancy::prelude::*;

use crate::models::Space;

pub async fn show(space: Current<Space>) -> Page {
    inertia::render("Spaces/Show", props! { space => json!({ "name": space.name }) })
}
