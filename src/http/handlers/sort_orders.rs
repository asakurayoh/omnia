use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;

use crate::models::{EntityType, ItemType, ItemTypeProperty, List, ListPreference, SortDirection, SortOrder, User};

/// The order that the user chose for a list: that of an item type, of an entity type, or of every item without either.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSortOrder {
    #[validate(invalid = "errors.invalid")]
    item_type_id: Option<Ulid>,
    #[validate(invalid = "errors.invalid")]
    entity_type_id: Option<Ulid>,
    /// As the address names it.
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    sort: String,
    #[validate(required.message("errors.required"), invalid = "errors.invalid")]
    direction: SortDirection,
}

/// Remembers the order, without an entry in the activity log. The page already shows the list in this order: it asked
/// for it with the address.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateSortOrder>,
) -> laravel::Result<NoContent> {
    let direction = Some(form.direction);
    let list = List::of_type(form.item_type_id, form.entity_type_id)?;
    let order = match list {
        List::Collection => SortOrder::named(&form.sort, direction, &[] as &[ItemTypeProperty]),
        List::Items(id) => {
            let item_type = ItemType::find_with_properties(id).await?;

            SortOrder::named(&form.sort, direction, &item_type.properties)
        }
        List::Entities(id) => {
            let entity_type = EntityType::find_with_properties(id).await?;

            SortOrder::named(&form.sort, direction, &entity_type.properties)
        }
    };
    let Some(order) = order else {
        invalid!("sort" => "errors.invalid");
    };
    ListPreference::remember_order(&user, list, &order).await?;

    Ok(NoContent)
}
