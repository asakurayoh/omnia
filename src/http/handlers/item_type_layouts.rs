use laravel::prelude::*;

use crate::actions::item_types;
use crate::models::{ItemType, ItemTypePolicy, LayoutFields};
use crate::support::toast;

/// The type's whole layout, its properties named by slug.
#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct UpdateItemTypeLayout {
    #[validate(required.message("errors.required"))]
    layout: LayoutFields,
}

pub async fn update(mut item_type: ItemType, Valid(form): Valid<UpdateItemTypeLayout>) -> laravel::Result<Redirect> {
    item_types::replace_layout(&mut item_type, form.layout).await?;

    toast::success_naming("item_types.layout_saved", &item_type.plural)?;

    Ok(Redirect::to("/item-types"))
}
