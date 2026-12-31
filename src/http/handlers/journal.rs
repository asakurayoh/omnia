use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::prelude::*;
use serde_json::{Value, json};
use tenancy::prelude::*;

use crate::models::{JournalEntry, Space};
use crate::support::addresses::SPACE_JOURNAL;
use crate::support::journal;

const PER_PAGE: u64 = 25;

pub async fn index(space: Current<Space>) -> laravel::Result<Response> {
    let path = SPACE_JOURNAL.in_space(&space);
    let entries = JournalEntry::query()
        .order_by(JournalEntry::created_at.desc())
        .order_by(JournalEntry::id.desc())
        .paginate(PER_PAGE)
        .await?;
    let (current, last) = (entries.current_page(), entries.last_page());
    if current > last {
        return Ok(Redirect::to(format!("{path}?page={last}")).into_response());
    }
    head::merge(Head::new().title(lang::get!("Journal")));

    let page = inertia::render(
        "Spaces/Journal",
        props! {
            entries => entries.items().iter().map(for_page).collect::<Vec<_>>(),
            pages => json!({ "path": path, "current": current, "last": last }),
        },
    );

    Ok(page.into_response())
}

fn for_page(entry: &JournalEntry) -> Value {
    json!({
        "id": entry.id,
        "who": entry.user_name,
        "what": journal::title(&entry.action).unwrap_or_else(|| entry.action.clone()),
        "details": journal::details(&entry.details),
        "at": entry.created_at,
    })
}
