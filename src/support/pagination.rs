//! Paginated lists shared by several pages.

use laravel::pagination::Paginator;
use laravel::prelude::*;

/// Where to go from a page past the last one: its last record was just deleted, or the address is an old one.
pub fn past_the_end<T>(page: &Paginator<T>) -> Option<Redirect> {
    (page.current_page() > page.last_page()).then(|| Redirect::to(page.url(page.last_page())))
}
