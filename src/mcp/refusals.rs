//! Why a tool refuses a call, in sentences: what the forms show under their fields, an assistant reads as text.

use laravel::validation::InvalidInput;
use thiserror::Error;
use url::form_urlencoded;

use crate::models::TypeProperty;

/// A refusal that the assistant reads, and can act on. Any other error is only logged.
#[derive(Debug, Error)]
#[error("{0}")]
pub struct Refused(String);

impl Refused {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    /// One line for each of `problems`.
    pub fn because(problems: &[String]) -> Self {
        Self(format!("Nothing was saved.\n- {}", problems.join("\n- ")))
    }
}

/// The errors of `invalid`, as the actions that write items and entities give them, with the name of the property that
/// each is about.
pub fn explained(invalid: &InvalidInput, properties: &[impl TypeProperty]) -> Vec<String> {
    let mut problems = Vec::new();
    for (field, messages) in invalid.errors() {
        let mut path = field.split('.');
        let named =
            match (path.next(), path.next(), path.next()) {
                (Some("values"), Some(id), row) => properties
                    .iter()
                    .find(|property| property.id().to_string() == id)
                    .map(|property| {
                        let row = row.and_then(|row| row.parse::<usize>().ok());
                        let entry = row.map(|row| format!(", entry {}", row + 1)).unwrap_or_default();
                        format!("{} (`{}`{entry})", property.label(), property.slug())
                    }),
                (Some("image"), None, None) => Some("Image".to_owned()),
                // A rule between several properties, whose sentence names them.
                (Some("rules"), Some(_), None) => Some("Values".to_owned()),
                _ => None,
            };
        let named = named.unwrap_or_else(|| field.clone());
        problems.extend(messages.iter().map(|message| format!("{named}: {}", sentence(message))));
    }

    problems
}

/// The translation key `message` of an error, with its parameters if any, as a sentence. One without a sentence here,
/// like that of a new kind of property, still says its name.
pub fn sentence(message: &str) -> String {
    let (key, query) = message.split_once('?').unwrap_or((message, ""));
    // The labels of several properties have the same name.
    let parameter = |name: &str| {
        let values: Vec<String> = form_urlencoded::parse(query.as_bytes())
            .filter(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
            .collect();

        values.join(", ")
    };

    match key {
        "errors.required" => "a value is required.".into(),
        "errors.invalid" => "this value isn't valid for the property: see its kind in `list_types`.".into(),
        "errors.too_long" => "this value is too long.".into(),
        "errors.whole_number" => "it must be a whole number.".into(),
        "errors.between" => format!(
            "it must be a number between {} and {}.",
            parameter("min"),
            parameter("max")
        ),
        "errors.at_least" => format!("it must be a number of at least {}.", parameter("min")),
        "errors.at_most" => format!("it must be a number of at most {}.", parameter("max")),
        "errors.date" => "it must be a date that exists: \"1965\", \"1965-08\" or \"1965-08-01\".".into(),
        "errors.date_year" => "it must be a year alone, like \"1965\".".into(),
        "errors.date_month" => "it must be a month with its year, like \"1965-08\".".into(),
        "errors.date_day" => "it must be a whole day, like \"1965-08-01\".".into(),
        "errors.min_length_one" | "errors.min_length_other" => {
            format!("it must have at least {} characters.", parameter("count"))
        }
        "errors.max_length_one" | "errors.max_length_other" => {
            format!("it must have at most {} characters.", parameter("count"))
        }
        "errors.required_when_filled" => format!("a value is required when {} has one.", parameter("name")),
        "errors.required_when_empty" => format!("a value is required when {} has none.", parameter("name")),
        "errors.required_when_yes" => format!("a value is required when {} is true.", parameter("name")),
        "errors.required_when_no" => format!("a value is required when {} is false.", parameter("name")),
        "errors.at_least_one" => format!("at least one of these needs a value: {}.", parameter("any")),
        "errors.at_most_one" => format!("only one of these can have a value: {}.", parameter("names")),
        "errors.in_order" => format!("{} must not be above {}.", parameter("first"), parameter("second")),
        "errors.url" => "it must be an address that starts with http:// or https://.".into(),
        "errors.isbn" => "it isn't a valid ISBN: check its digits.".into(),
        "errors.barcode" => "it isn't a valid barcode: check its digits.".into(),
        "errors.image_type" => "it isn't an image that Omnia accepts: send a JPEG, a PNG, a WebP or an AVIF.".into(),
        "errors.image_size" => "it's over 10 MB.".into(),
        "errors.image_unreadable" => "it can't be read: it's damaged or too large.".into(),
        _ => format!(
            "it isn't valid ({}).",
            key.trim_start_matches("errors.").replace('_', " ")
        ),
    }
}
