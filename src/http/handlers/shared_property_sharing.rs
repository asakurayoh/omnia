use laravel::prelude::*;

use crate::actions::shared_properties;
use crate::models::{ItemTypePolicy, SharedProperty, User};
use crate::support::toast;

/// Stop sharing the property: each type that uses it keeps its own.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    shared_property: SharedProperty,
) -> laravel::Result<Redirect> {
    user.authorize(ItemTypePolicy::manage, ()).await?;

    let label = shared_property.label.clone();
    shared_properties::stop_sharing(shared_property).await?;

    toast::success_naming("shared_properties.unshared", &label)?;

    Ok(Redirect::to("/item-types"))
}
