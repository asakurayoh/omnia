//! Messages for the page that carry more than a translation key.

use url::form_urlencoded::Serializer;

/// The translation `key` with `names` as its `{names}`, separated by commas: see `docs/localization.md`.
pub fn naming<'a>(key: &str, names: impl IntoIterator<Item = &'a str>) -> String {
    let names = names.into_iter().collect::<Vec<_>>().join(", ");

    with_params(key, [("names", names.as_str())])
}

/// The translation `key` with the values of its placeholders, by name. The page joins those of the same name as in a
/// sentence of its language: with “or” for `any`, with “and” for the others.
pub fn with_params<'a>(key: &str, params: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    format!("{key}?{}", Serializer::new(String::new()).extend_pairs(params).finish())
}
