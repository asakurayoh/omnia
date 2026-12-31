use laravel::head::{self, Head};
use laravel::inertia;
use laravel::prelude::*;
use tenancy::prelude::*;

use crate::models::{Role, Space};
use crate::support::addresses::SPACE_LANGUAGE;

/// The home page of a space. The first manager who comes chooses its language first.
pub async fn show(space: Current<Space>, request: Request) -> Response {
    if !space.language_confirmed && request.extension::<Role>() == Some(&Role::Manager) {
        return Redirect::to(SPACE_LANGUAGE.in_space(&space)).into_response();
    }
    head::merge(Head::new().title(&space.name));

    inertia::render("Spaces/Show", ()).into_response()
}
