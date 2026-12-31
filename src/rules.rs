//! Validation rules that several forms share.

use laravel::prelude::*;
use laravel::validation::{Rule, Rules};

/// The rules of an address that an account can have, for the `email` field of a form.
pub async fn email<T>(_form: &T, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
    Ok(rules.field(
        "email",
        [
            Rule::max_length(255).message("This text is too long."),
            Rule::email().message("This address is not valid."),
        ],
    ))
}
