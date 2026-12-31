//! Validation rules that several forms share.

use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidationRule};

/// The rules of an address that an account can have, for the `email` field of a form.
pub async fn email<T>(_form: &T, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
    Ok(rules.field("email", address()))
}

/// A short text, like the name of someone or something.
pub struct OneLine;

impl ValidationRule for OneLine {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let text = field.value.and_then(|value| value.as_str()).unwrap_or_default();
        if text.chars().count() > 255 {
            return Err(field.reject("This text is too long."));
        }
        if text.contains(char::is_control) {
            return Err(field.reject("This text must fit on one line."));
        }

        Ok(())
    }
}

/// The address that someone chooses for a space or an item type, as it is in the path of a page.
pub struct PathSegment;

impl ValidationRule for PathSegment {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let address = field.value.and_then(|value| value.as_str()).unwrap_or_default();
        let has_only_allowed = address
            .chars()
            .all(|character| matches!(character, 'a'..='z' | '0'..='9' | '-'));
        if !has_only_allowed || !(2..=40).contains(&address.len()) || address.starts_with('-') || address.ends_with('-')
        {
            return Err(field.reject("Use 2 to 40 characters: letters without accents, digits and hyphens. A hyphen can't come first or last."));
        }

        Ok(())
    }
}

/// What an email address must be, whatever the name of its field.
pub fn address() -> [Rule; 2] {
    [
        Rule::max_length(255).message("This text is too long."),
        Rule::email().message("This address is not valid."),
    ]
}
