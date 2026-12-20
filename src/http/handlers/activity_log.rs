use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::{ActivityEntry, ActivityLogPolicy, AuthorFilter, ItemType, LogName, User};

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    log: Option<LogName>,
    /// A user's id, or another author like `console`.
    #[validate(max_length(32))]
    author: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(mut filters): Query<Filters>,
) -> laravel::Result<Page> {
    user.authorize(ActivityLogPolicy::view, ()).await?;

    let author = filters.author.as_deref().and_then(AuthorFilter::parse);
    // An unknown author is ignored, so the page and its links don't keep it either...
    if author.is_none() {
        filters.author = None;
    }
    let entries = ActivityEntry::page(filters.log, author).await?.appends(&filters);
    let user_names: Vec<_> = User::by_name()
        .await?
        .iter()
        .map(|user| json!({ "id": user.id.to_string(), "name": user.name }))
        .collect();
    let item_type_names: Vec<_> = ItemType::query()
        .get()
        .await?
        .iter()
        .map(|item_type| json!({ "id": item_type.id.to_string(), "plural": item_type.plural }))
        .collect();

    Ok(inertia::render(
        "ActivityLog/Index",
        props! {
            entries,
            filters,
            users => user_names,
            itemTypes => item_type_names,
        },
    ))
}
