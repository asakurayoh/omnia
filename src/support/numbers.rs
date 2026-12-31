//! Exact numbers, as people type and read them in the language of the request.

use laravel::numeric::Decimal;

use crate::support::locale::Locale;

/// The number that someone typed, or `None` when it isn't one.
///
/// French writes a decimal comma, but a point works too. In English, a comma could separate thousands, so it is refused.
pub fn read(text: &str) -> Option<Decimal> {
    let mut text: String = text.chars().filter(|character| !character.is_whitespace()).collect();
    text = text.replace('−', "-");
    if Locale::current() == Locale::Fr {
        text = text.replace(',', ".");
    }
    let unsigned = text.strip_prefix('-').unwrap_or(&text);
    // One side of the point can be empty, like in `.5`, but not both...
    let (whole, decimals) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    // `Decimal` alone would take an exponent, like `1e5`...
    let are_digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if (whole.is_empty() && decimals.is_empty()) || !are_digits(whole) || !are_digits(decimals) {
        return None;
    }
    let sign = if unsigned.len() < text.len() { "-" } else { "" };

    format!("{sign}0{whole}.{decimals}0")
        .parse::<Decimal>()
        .ok()
        .map(|number| number.normalized())
}

/// A number as people of this language write it, without needless zeros.
pub fn show(number: &Decimal) -> String {
    let text = number.normalized().to_string();

    match Locale::current() {
        Locale::En => text,
        Locale::Fr => text.replace('.', ","),
    }
}

/// How many digits it takes to write a number, on both sides of the point.
pub fn digits(number: &Decimal) -> usize {
    let text = number.normalized().abs().to_string();

    text.trim_start_matches('0').bytes().filter(u8::is_ascii_digit).count()
}
