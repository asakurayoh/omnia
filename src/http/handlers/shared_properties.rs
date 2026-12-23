use laravel::prelude::*;

use crate::actions::shared_properties;
use crate::models::{ItemTypePolicy, PropertyFields, SharedProperty, User};
use crate::support::toast;

/// What is common to every type that uses the property; whether it's required isn't, and is ignored.
#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct StoreSharedProperty {
    property: PropertyFields,
}

pub async fn store(Valid(form): Valid<StoreSharedProperty>) -> laravel::Result<Redirect> {
    let shared = shared_properties::create(form.property).await?;

    toast::success_naming("shared_properties.saved", &shared.label)?;

    Ok(Redirect::to("/item-types"))
}

#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct UpdateSharedProperty {
    property: PropertyFields,
    /// Whether the change may delete the values that items associate with its entities.
    #[serde(default)]
    delete_values: bool,
}

pub async fn update(
    mut shared_property: SharedProperty,
    Valid(form): Valid<UpdateSharedProperty>,
) -> laravel::Result<Redirect> {
    shared_properties::update(&mut shared_property, form.property, form.delete_values).await?;

    toast::success_naming("shared_properties.saved", &shared_property.label)?;

    Ok(Redirect::to("/item-types"))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    shared_property: SharedProperty,
) -> laravel::Result<Redirect> {
    user.authorize(ItemTypePolicy::manage, ()).await?;

    let label = shared_property.label.clone();
    shared_properties::delete(shared_property).await?;

    toast::success_naming("shared_properties.deleted", &label)?;

    Ok(Redirect::to("/item-types"))
}
