//! The views that users save. Their changes make no entry in the activity log.

use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{EntityType, ItemType, List, PropertyFilters, SavedView, SentFilters, User};

/// Save the filters `sent` for the user's list under a name.
pub async fn create(user: &User, list: List, name: String, sent: &SentFilters) -> laravel::Result<SavedView> {
    let (item_type_id, entity_type_id) = list.keys();
    let user_id = user.id;

    db::transaction(async move |_| {
        let filters = read_filters(list, sent).await?.stored();
        if filters.is_empty() {
            invalid!("filters" => "errors.view_without_filter");
        }

        free_name(async move {
            create!(SavedView {
                user_id,
                item_type_id,
                entity_type_id,
                name,
                filters
            })
            .await
        })
        .await
    })
    .await
}

/// The filters `sent` that make sense for the list. Its type is locked until the end of the transaction: a merge, which
/// changes the entities of every view, is then over, or waits for this one.
async fn read_filters(list: List, sent: &SentFilters) -> laravel::Result<PropertyFilters> {
    match list {
        // Every item has no filters.
        List::Collection => invalid!("item_type_id" => "errors.invalid"),
        List::Items(id) => {
            ItemType::query().shared_lock().find_or_fail(id).await?;
            let item_type = ItemType::find_with_properties(id).await?;

            PropertyFilters::read(sent, &item_type.properties).await
        }
        List::Entities(id) => {
            EntityType::query().shared_lock().find_or_fail(id).await?;
            let entity_type = EntityType::find_with_properties(id).await?;

            PropertyFilters::read(sent, &entity_type.properties).await
        }
    }
}

pub async fn rename(view: &mut SavedView, name: String) -> laravel::Result<()> {
    free_name(async move { update!(view { name }).await }).await
}

/// Write a name, or refuse it when another view of the list has it: the database decides, as two views can be saved at
/// once. In a savepoint, so that the refusal only undoes this.
async fn free_name<T: Send>(write: impl Future<Output = laravel::Result<T>> + Send) -> laravel::Result<T> {
    match db::transaction(async move |_| write.await).await {
        Err(error) if db::is_unique_violation(&error) => invalid!("name" => "errors.view_name_taken"),
        written => written,
    }
}
