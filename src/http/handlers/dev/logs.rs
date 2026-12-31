use laravel::prelude::*;

use crate::support::logs::{self, Entry, Level};

#[laravel::query]
pub struct Filters {
    #[default]
    level: Level,
    #[default]
    search: String,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Json<Vec<Entry>>> {
    let entries = logs::latest(&laravel::config().logging.path, filters.level, &filters.search)?;

    Ok(Json(entries))
}
