use laravel::prelude::*;
use laravel::str::Ulid;
use serde_json::{Map, Value};

use crate::actions::saved_views;
use crate::models::{List, SavedView, SentFilters, User};
use crate::support::toast;

/// The filters of the list of an item type or of an entity type, under a name.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreSavedView {
    #[validate(invalid = "errors.invalid")]
    item_type_id: Option<Ulid>,
    #[validate(invalid = "errors.invalid")]
    entity_type_id: Option<Ulid>,
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    name: String,
    /// By the slug of their property, as the address has them.
    #[serde(default)]
    #[validate(invalid = "errors.invalid")]
    filters: Map<String, Value>,
}

/// The new view isn't chosen: only its choice in the list of views does that.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreSavedView>,
) -> laravel::Result<Redirect> {
    let sent = SentFilters::from(form.filters);
    let list = List::of_type(form.item_type_id, form.entity_type_id)?;
    let view = saved_views::create(&user, list, form.name, &sent).await?;

    toast::success_naming("views.saved", &view.name)?;

    Ok(Redirect::back())
}

/// Its filters never change.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSavedView {
    #[validate(required.message("errors.required"), max_length(255).message("errors.too_long"))]
    name: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<Ulid>,
    Valid(form): Valid<UpdateSavedView>,
) -> laravel::Result<Redirect> {
    let mut view = SavedView::owned_by(&user).find_or_fail(id).await?;
    saved_views::rename(&mut view, form.name).await?;

    toast::success_naming("views.renamed", &view.name)?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<Ulid>) -> laravel::Result<Redirect> {
    let view = SavedView::owned_by(&user).find_or_fail(id).await?;
    let name = view.name.clone();
    view.delete().await?;

    toast::success_naming("views.deleted", &name)?;

    Ok(Redirect::back())
}
