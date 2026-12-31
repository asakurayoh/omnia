use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::memberships;
use crate::models::{SpaceState, User};

/// Lead to the only space of the person, or show those that they can choose from.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let spaces = memberships::spaces(&user).await?;
    // A closed space leads back here, so it is listed even alone...
    if let [space] = spaces.as_slice()
        && space.state == SpaceState::Open
        && !user.superadmin
    {
        return Ok(Redirect::to(space.path()).into_response());
    }

    head::merge(Head::new().title(lang::get!("Home page")));
    let page = inertia::render(
        "Home",
        props! {
            spaces => spaces
                .iter()
                .map(|space| json!({ "name": space.name, "path": space.path(), "state": space.state }))
                .collect::<Vec<_>>(),
        },
    );

    Ok(page.into_response())
}
