use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::str::Ulid;

use crate::models::{ItemType, ListDisplay, ListPreference, User};

/// How the user sees the items of a type, or of every type without any. Entities have no grid.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateListDisplay {
    #[validate(invalid = "errors.invalid")]
    item_type_id: Option<Ulid>,
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    display: ListDisplay,
}

/// Remembers it, without an entry in the activity log. The page already shows the list this way.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateListDisplay>,
) -> laravel::Result<NoContent> {
    if let Some(id) = form.item_type_id {
        ItemType::query().find_or_fail(id).await?;
    }
    ListPreference::remember_display(&user, form.item_type_id, form.display).await?;

    Ok(NoContent)
}
