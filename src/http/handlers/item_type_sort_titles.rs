use laravel::prelude::*;

use crate::actions::item_types;
use crate::models::{ItemType, ItemTypePolicy};
use crate::support::toast;

/// The lines of the type's sort title, their properties named by slug; none for the title, then the subtitle.
#[laravel::input]
#[validate(authorize(ItemTypePolicy::manage))]
pub struct UpdateItemTypeSortTitle {
    #[serde(default)]
    #[validate(max_items(100).message("errors.invalid"))]
    sort_title: Vec<Vec<String>>,
}

pub async fn update(mut item_type: ItemType, Valid(form): Valid<UpdateItemTypeSortTitle>) -> laravel::Result<Redirect> {
    item_types::replace_sort_title(&mut item_type, form.sort_title).await?;

    toast::success_naming("types.sort_title_saved", &item_type.plural)?;

    Ok(Redirect::to("/item-types"))
}
