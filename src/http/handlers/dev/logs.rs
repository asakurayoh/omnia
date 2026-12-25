use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::dev_logs::{self, Filters, Level, SHOWN};

#[laravel::query]
pub struct LogFilters {
    level: Option<Level>,
    #[default]
    search: String,
}

/// The application's latest logs, newest first.
pub async fn index(Query(LogFilters { level, search }): Query<LogFilters>) -> laravel::Result<Page> {
    let entries = dev_logs::latest(Filters {
        level,
        search: search.clone(),
    })
    .await?;

    Ok(inertia::render(
        "Dev/Logs",
        props! { entries, level, search, shown => SHOWN },
    ))
}
