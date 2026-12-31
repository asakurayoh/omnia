use laravel::prelude::*;
use serde_json::{Value, json};
use tenancy::Tenantable;

use crate::actions::{developer, memberships, visits};
use crate::models::{Installation, SignInRequest, Space, User};

#[laravel::query]
pub struct Page {
    /// The path of the page that shows the toolbar.
    #[default]
    path: String,
}

/// What the toolbar shows about a page, and what it can open.
pub async fn show(Query(page): Query<Page>, request: Request) -> laravel::Result<Json<Value>> {
    let user: Option<User> = request.user().await?;
    let address = page.path.split('/').nth(1).unwrap_or_default();
    let space = Space::find_by_path(address).await?;
    let (role, visiting) = match (&user, &space) {
        (Some(user), Some(space)) => (
            memberships::role(user, space).await?,
            visits::is_visiting(user, space).await?,
        ),
        _ => (None, false),
    };
    let waits_for_code = SignInRequest::of(request.session()?)
        .await?
        .is_some_and(|request| request.is_open());

    let users = User::query().order_by(User::name).order_by(User::id).get().await?;
    let spaces = Space::query().order_by(Space::name).order_by(Space::id).get().await?;

    Ok(Json(json!({
        "user": user.map(|user| json!({ "name": user.name, "superadmin": user.superadmin })),
        "space": space.map(|space| space.name),
        "role": role,
        "visiting": visiting,
        "installed": Installation::current().await?.is_installed(),
        "waitsForCode": waits_for_code,
        "database": developer::local_database(),
        "users": users
            .iter()
            .map(|user| json!({ "id": user.id, "name": user.name, "email": user.email }))
            .collect::<Vec<_>>(),
        "spaces": spaces
            .iter()
            .map(|space| json!({
                "id": space.id,
                "name": space.name,
                "address": space.address,
                "state": space.state,
                "beingDeleted": space.is_being_deleted(),
            }))
            .collect::<Vec<_>>(),
    })))
}
