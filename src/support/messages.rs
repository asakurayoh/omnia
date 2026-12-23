//! Messages for the page that carry more than a translation key.

use url::form_urlencoded::Serializer;

/// The translation `key` with `names` as its `{names}`, separated by commas: see `docs/localization.md`.
pub fn naming<'a>(key: &str, names: impl IntoIterator<Item = &'a str>) -> String {
    let names = names.into_iter().collect::<Vec<_>>().join(", ");

    format!(
        "{key}?{}",
        Serializer::new(String::new()).append_pair("names", &names).finish()
    )
}
