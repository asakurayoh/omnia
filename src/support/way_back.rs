//! The way back to a list, from an address that the browser sends.

use ::url::Url;
use laravel::url;

/// The path and the query string of `address`, when it's a page of one of `lists`, by their paths. `None` for any other
/// address: a redirect must lead neither to another site nor to the page of what was just deleted.
pub fn to_one_of(lists: &[impl AsRef<str>], address: &str) -> Option<String> {
    let home = Url::parse(&url::to("/")).ok()?;
    // Read as a browser does, which takes `//host` and `/\host` for other sites.
    let read = home.join(address).ok()?;
    if read.origin() != home.origin() || !lists.iter().any(|list| list.as_ref() == read.path()) {
        return None;
    }

    Some(match read.query() {
        Some(query) => format!("{}?{query}", read.path()),
        None => read.path().to_owned(),
    })
}
