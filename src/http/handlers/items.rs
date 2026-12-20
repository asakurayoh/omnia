use std::collections::HashMap;

use laravel::prelude::*;
use laravel::str::Ulid;
use serde_json::Value;

use crate::actions::items;
use crate::models::{Item, ItemPolicy, User};

/// A new item. Its values are checked against its type's properties by `actions::items`.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreItem {
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    item_type_id: Ulid,
    #[serde(default)]
    values: HashMap<String, Value>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreItem>,
) -> laravel::Result<Redirect> {
    items::create(&user, form.item_type_id, form.values).await?;

    Ok(Redirect::to("/"))
}

#[laravel::input]
#[validate(authorize(ItemPolicy::manage, route))]
pub struct UpdateItem {
    #[serde(default)]
    values: HashMap<String, Value>,
}

pub async fn update(mut item: Item, Valid(form): Valid<UpdateItem>) -> laravel::Result<Redirect> {
    items::update(&mut item, form.values).await?;

    Ok(Redirect::to("/"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, item: Item) -> laravel::Result<Redirect> {
    user.authorize(ItemPolicy::manage, &item).await?;
    items::delete(item).await?;

    Ok(Redirect::to("/"))
}
