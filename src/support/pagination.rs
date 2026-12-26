//! Paginated lists shared by several pages.

use laravel::pagination::Paginator;
use laravel::prelude::*;

/// To a page of the list at `path`.
pub fn to_page(path: &str, page: u64) -> Redirect {
    Redirect::to(match page {
        1 => path.to_owned(),
        page => format!("{path}?page={page}"),
    })
}

/// Where to go from a page past the last one: its last record was just deleted, or the address is an old one.
pub fn past_the_end<T>(page: &Paginator<T>) -> Option<Redirect> {
    (page.current_page() > page.last_page()).then(|| Redirect::to(page.url(page.last_page())))
}
