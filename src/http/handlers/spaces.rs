use laravel::head::{self, Head};
use laravel::inertia;
use laravel::prelude::*;
use tenancy::prelude::*;

use crate::actions::visits;
use crate::models::{Role, Space};
use crate::support::addresses::SPACE_LANGUAGE;

/// The home page of a space. The first manager who comes chooses its language first. A visitor doesn't: the choice
/// belongs to the managers.
pub async fn show(space: Current<Space>, request: Request) -> Response {
    let is_manager = request.extension::<Role>() == Some(&Role::Manager) && !visits::is_under_way();
    if !space.language_confirmed && is_manager {
        return Redirect::to(SPACE_LANGUAGE.in_space(&space)).into_response();
    }
    head::merge(Head::new().title(&space.name));

    inertia::render("Spaces/Show", ()).into_response()
}
