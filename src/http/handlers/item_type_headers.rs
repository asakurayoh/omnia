use laravel::prelude::*;

use crate::actions::item_types;
use crate::models::{HeaderFields, ItemType, ItemTypePolicy};
use crate::support::toast;

/// The type's whole header, its properties named by slug.
#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct UpdateItemTypeHeader {
    #[validate(required.message("errors.required"))]
    header: HeaderFields,
}

pub async fn update(mut item_type: ItemType, Valid(form): Valid<UpdateItemTypeHeader>) -> laravel::Result<Redirect> {
    item_types::replace_header(&mut item_type, form.header).await?;

    toast::success_naming("item_types.header_saved", &item_type.plural)?;

    Ok(Redirect::to("/item-types"))
}
