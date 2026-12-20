use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions::item_types;
use crate::models::ItemTypePolicy;

/// The ids of the item types, in the order the administrator dragged them into.
#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct UpdateItemTypeOrder {
    #[validate(distinct.message("errors.invalid"), max_items(1000).message("errors.invalid"))]
    ids: Vec<Ulid>,
}

pub async fn update(Valid(form): Valid<UpdateItemTypeOrder>) -> laravel::Result<Redirect> {
    item_types::reorder(&form.ids).await?;

    Ok(Redirect::to("/item-types"))
}
