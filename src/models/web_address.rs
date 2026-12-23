//! The value of a property of the `url` kind: a web address, with an optional text to show in its place.
//! `resources/js/lib/web-address.ts` reads addresses by the same rules in the browser; both run the cases of
//! `tests/fixtures/web-addresses.json`. The server never opens an address.

use serde_json::{Value, json};
use url::Url;

use crate::models::property::TEXT_LENGTH;
use crate::models::values::is_space;

/// The most characters of an address.
const ADDRESS_LENGTH: usize = 2048;

/// The value to store for `value`, `{ "url": …, "text": … }`, without its text when it's empty; the error is a
/// translation key.
pub(super) fn check(value: &Value) -> Result<Value, String> {
    let fields = value.as_object().ok_or("errors.invalid")?;
    if fields.keys().any(|key| key != "url" && key != "text") {
        return Err("errors.invalid".into());
    }
    let field = |name: &str| match fields.get(name) {
        None | Some(Value::Null) => Ok(""),
        Some(Value::String(text)) => Ok(text.trim_matches(is_space)),
        Some(_) => Err("errors.invalid"),
    };

    let (typed, text) = (field("url")?, field("text")?);
    if typed.is_empty() {
        return Err("errors.required".into());
    }
    let address = normalize(typed).ok_or("errors.url")?;
    if address.len() > ADDRESS_LENGTH || text.chars().count() > TEXT_LENGTH as usize {
        return Err("errors.too_long".into());
    }

    Ok(if text.is_empty() {
        json!({ "url": address })
    } else {
        json!({ "url": address, "text": text })
    })
}

/// The address as it's stored, as a browser would write it, or `None` unless it's `http` or `https`, with a host and
/// without a user name nor a password. `https://` is added to one that starts with a domain.
fn normalize(typed: &str) -> Option<String> {
    // No scheme that a browser opens has a dot, but `example.com:8080` would be read as one.
    let starts_with_domain = typed.split(['/', '?', '#', ':']).next()?.contains('.');
    let url = if starts_with_domain {
        Url::parse(&format!("https://{typed}"))
    } else {
        Url::parse(typed)
    }
    .ok()?;

    let is_accepted = matches!(url.scheme(), "http" | "https")
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none();
    if !is_accepted {
        return None;
    }

    let address = url.as_str();
    let is_bare_domain = url.path() == "/" && url.query().is_none() && url.fragment().is_none();

    Some(match address.strip_suffix('/') {
        // The parser adds the slash.
        Some(bare) if is_bare_domain && !typed.ends_with('/') => bare.to_owned(),
        _ => address.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::normalize;

    #[derive(Deserialize)]
    struct Case {
        typed: String,
        stored: Option<String>,
    }

    #[test]
    fn addresses_are_read_as_in_the_browser() {
        let cases: Vec<Case> =
            serde_json::from_str(include_str!("../../tests/fixtures/web-addresses.json")).expect("the cases");

        for Case { typed, stored } in cases {
            assert_eq!(normalize(&typed), stored, "{typed}");
        }
    }
}
