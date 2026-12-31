pub mod first_manager;
pub mod installation;
pub mod manager_requests;
pub mod space_closure;
pub mod space_deletion;
pub mod spaces;
pub mod visit;

use laravel::inertia;
use laravel::prelude::*;

use crate::models::Space;
use crate::support::addresses::ADMIN_SPACE;

/// Go back to the page of a space, with a message.
fn back_to(space: &Space, message: String) -> laravel::Result<Redirect> {
    inertia::flash("toast", message)?;
    let id = space.id.to_string();

    Ok(Redirect::to(ADMIN_SPACE.with(|_| Some(&id))))
}
