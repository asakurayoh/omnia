//! What people read about the kinds of fields, in the language of the request.

use laravel::lang;
use serde::Serialize;

use crate::models::FieldKind;

/// A kind that a manager can choose.
#[derive(Serialize)]
pub struct Kind {
    pub value: FieldKind,
    pub title: String,
    /// What a value of this kind is.
    pub help: String,
    pub longest: Option<i32>,
}

pub fn all() -> Vec<Kind> {
    [
        FieldKind::Text,
        FieldKind::LongText,
        FieldKind::Number,
        FieldKind::Year,
        FieldKind::Date,
        FieldKind::Duration,
        FieldKind::Link,
        FieldKind::YesNo,
    ]
    .map(describe)
    .into()
}

pub fn describe(kind: FieldKind) -> Kind {
    let (title, help) = match kind {
        FieldKind::Text => (
            lang::get!("Text"),
            lang::get!("One line, 255 characters at most. It can be an ISBN, a barcode or an email."),
        ),
        FieldKind::LongText => (
            lang::get!("Long text"),
            lang::get!("Several lines, 10,000 characters at most."),
        ),
        FieldKind::Number => (
            lang::get!("Number"),
            lang::get!("An exact number, with up to 4 decimals and 15 digits."),
        ),
        FieldKind::Year => (lang::get!("Year"), lang::get!("From 1 to 9999.")),
        FieldKind::Date => (lang::get!("Date"), lang::get!("A day, a month and a year.")),
        FieldKind::Duration => (lang::get!("Duration"), lang::get!("For example: 1h33m40s.")),
        FieldKind::Link => (
            lang::get!("Link"),
            lang::get!("The address of a web page, with a text to show if you want."),
        ),
        FieldKind::YesNo => (lang::get!("Yes/no"), lang::get!("A box to check. It starts with “No”.")),
    };

    Kind {
        value: kind,
        title,
        help,
        longest: kind.longest(),
    }
}
