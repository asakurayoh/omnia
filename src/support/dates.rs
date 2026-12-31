//! Dates as people read them. They are in UTC, like the task that erases spaces.

use laravel::time::{Dates, Timestamp};

use crate::support::locale::Locale;

const FRENCH_MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// The day in full, like "January 30, 2027" or "30 janvier 2027".
pub fn long(time: Timestamp, language: Locale) -> String {
    match language {
        Locale::En => time.format("%B %-d, %Y").to_string(),
        Locale::Fr => {
            let date = time.in_tz("UTC").expect("UTC always exists").date();
            let day = match date.day() {
                1 => "1er".to_owned(),
                day => day.to_string(),
            };
            let month = FRENCH_MONTHS[usize::from(date.month().unsigned_abs()) - 1];

            format!("{day} {month} {}", date.year())
        }
    }
}
