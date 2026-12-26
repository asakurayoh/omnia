//! What an administrator requires of the values of a property: the format of a text, how long it is, the limits of a
//! number, how precise a date is, or how many images a gallery takes. `resources/js/lib/property-rules.ts` applies the
//! same rules in the browser; the formats of both are tested against `tests/fixtures/text-formats.json`.

use laravel::db;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::property::TEXT_LENGTH;
use crate::models::values::is_space;
use crate::models::{DatePrecision, IsbnRanges, PartialDate, PropertyKind};

/// The rules of a property, or of the value it associates with each entity. Each kind has its own: see
/// [`PropertyRules::of_kind`].
#[laravel::input]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, db::Json)]
pub struct PropertyRules {
    /// What a text must be; without one, it's any text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(invalid = "errors.invalid")]
    pub format: Option<TextFormat>,
    /// The fewest and the most characters of a long text, or of a text without a format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(invalid = "errors.invalid")]
    pub min_length: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(invalid = "errors.invalid")]
    pub max_length: Option<u32>,
    /// The limits of a number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(invalid = "errors.invalid")]
    pub min: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(invalid = "errors.invalid")]
    pub max: Option<i64>,
    /// How precise a date is; without one, each value chooses its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(invalid = "errors.invalid")]
    pub precision: Option<DatePrecision>,
    /// The most images of a gallery, which always has a limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(invalid = "errors.invalid")]
    pub max_images: Option<u32>,
}

/// The most images of a gallery, unless its administrator says otherwise.
const DEFAULT_IMAGES: u32 = 10;

/// The highest limit that an administrator can choose.
const MOST_IMAGES: u32 = 50;

/// The largest whole number that JavaScript holds exactly.
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

impl PropertyRules {
    /// Only the rules that a property of `kind` has, or `None` without any.
    pub(super) fn of_kind(self, kind: PropertyKind) -> Option<Self> {
        let lengths = Self {
            min_length: self.min_length,
            max_length: self.max_length,
            ..Self::default()
        };
        let rules = match kind {
            PropertyKind::Text if self.format.is_some() => Self {
                format: self.format,
                ..Self::default()
            },
            PropertyKind::Text | PropertyKind::LongText => lengths,
            PropertyKind::Number => Self {
                min: self.min,
                max: self.max,
                ..Self::default()
            },
            PropertyKind::Date => Self {
                precision: self.precision,
                ..Self::default()
            },
            PropertyKind::Gallery => Self {
                max_images: Some(self.most_images()),
                ..Self::default()
            },
            PropertyKind::Boolean | PropertyKind::Url | PropertyKind::Entity | PropertyKind::Item => Self::default(),
        };

        (rules != Self::default()).then_some(rules)
    }

    /// The rules of a property of `kind` that make no sense, by name, each with its error.
    pub(super) fn errors(&self, kind: PropertyKind) -> Vec<(&'static str, String)> {
        let longest = match kind {
            PropertyKind::Text => TEXT_LENGTH,
            _ => u32::MAX,
        };
        let mut errors = Vec::new();

        for (name, length) in [("min_length", self.min_length), ("max_length", self.max_length)] {
            if length.is_some_and(|length| !(1..=longest).contains(&length)) {
                let max = (kind == PropertyKind::Text).then_some(i64::from(longest));
                errors.extend(outside(Some(1), max).map(|message| (name, message)));
            }
        }
        if self.max_images.is_some_and(|most| !(1..=MOST_IMAGES).contains(&most)) {
            errors.extend(outside(Some(1), Some(MOST_IMAGES.into())).map(|message| ("max_images", message)));
        }
        for (name, limit) in [("min", self.min), ("max", self.max)] {
            if limit.is_some_and(|limit| limit.unsigned_abs() > MAX_SAFE_INTEGER) {
                errors.push((name, "errors.invalid".into()));
            }
        }
        if errors.is_empty() {
            if self.min_length.zip(self.max_length).is_some_and(|(min, max)| min > max) {
                errors.push(("min_length", "errors.min_above_max".into()));
            }
            if self.min.zip(self.max).is_some_and(|(min, max)| min > max) {
                errors.push(("min", "errors.min_above_max".into()));
            }
        }

        errors
    }

    /// The most images of a gallery with these rules.
    pub fn most_images(&self) -> u32 {
        self.max_images.unwrap_or(DEFAULT_IMAGES)
    }

    /// The error of a number outside the limits.
    pub(super) fn check_number(&self, number: i64) -> Result<(), String> {
        let too_small = self.min.is_some_and(|min| number < min);
        let too_large = self.max.is_some_and(|max| number > max);
        if !too_small && !too_large {
            return Ok(());
        }

        outside(self.min, self.max).map_or(Ok(()), Err)
    }

    /// The error of a date that has another precision than the one asked for.
    pub(super) fn check_precision(&self, date: PartialDate) -> Result<(), String> {
        match self.precision {
            Some(precision) if precision != date.precision() => Err(precision.error().into()),
            _ => Ok(()),
        }
    }

    /// The error of a text with too few or too many characters.
    pub(super) fn check_length(&self, length: usize) -> Result<(), String> {
        let length = u32::try_from(length).unwrap_or(u32::MAX);

        match (self.min_length, self.max_length) {
            (Some(min), _) if length < min => Err(length_message("errors.min_length", min)),
            (_, Some(max)) if length > max => Err(length_message("errors.max_length", max)),
            _ => Ok(()),
        }
    }
}

/// The message that asks for a number within limits, with the limits as its parameters: see `docs/localization.md`.
fn outside(min: Option<i64>, max: Option<i64>) -> Option<String> {
    match (min, max) {
        (Some(min), Some(max)) => Some(format!("errors.between?min={min}&max={max}")),
        (Some(min), None) => Some(format!("errors.at_least?min={min}")),
        (None, Some(max)) => Some(format!("errors.at_most?max={max}")),
        (None, None) => None,
    }
}

fn length_message(key: &str, count: u32) -> String {
    let form = if count == 1 { "one" } else { "other" };

    format!("{key}_{form}?count={count}")
}

/// A format of a text, whose value has a check digit: it's stored without spaces nor hyphens, and shown its own way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TextFormat {
    /// The number of a book, of 10 or 13 digits; the last of 10 may be an `X`.
    Isbn,
    /// The number under a barcode: a UPC of 12 digits, or an EAN of 8 or 13.
    Barcode,
}

impl TextFormat {
    /// The error of a text that isn't in the format, which a user may accept, unlike any other.
    pub(super) fn error(self) -> &'static str {
        match self {
            Self::Isbn => "errors.isbn",
            Self::Barcode => "errors.barcode",
        }
    }

    /// The text as it's stored, without its spaces and hyphens, or `None` when it isn't in the format.
    pub fn normalize(self, text: &str) -> Option<String> {
        let text = without_separators(text).replace('x', "X");
        let is_valid = match (self, text.len()) {
            (Self::Isbn, 10) => is_isbn_10(&text),
            (Self::Isbn, 13) => (text.starts_with("978") || text.starts_with("979")) && is_gtin(&text),
            (Self::Barcode, 8 | 12 | 13) => is_gtin(&text),
            _ => false,
        };

        is_valid.then_some(text)
    }

    /// The text as it's shown, or as it is when it isn't in the format. An ISBN has its hyphens where `ranges` put them,
    /// or none when they don't have its range.
    pub fn show(self, text: &str, ranges: &IsbnRanges) -> String {
        let Some(normalized) = self.normalize(text) else {
            return text.to_owned();
        };

        match self {
            Self::Isbn => ranges
                .split(&normalized)
                .map_or_else(|| normalized.clone(), |parts| parts.join("-")),
            Self::Barcode => normalized,
        }
    }
}

/// The digits of a search for a number, maybe the start of an ISBN written with its hyphens or without, or `None` for
/// any other search.
pub(super) fn searched_number(search: &str) -> Option<String> {
    let number = without_separators(search);
    let digits = number.strip_suffix(['x', 'X']).unwrap_or(&number);

    (!digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())).then_some(number)
}

fn without_separators(text: &str) -> String {
    text.chars()
        .filter(|character| !is_space(*character) && !is_hyphen(*character))
        .collect()
}

/// The hyphen of the keyboard, the ones of typography, and the en dash that a page may have in their place.
fn is_hyphen(character: char) -> bool {
    matches!(character, '-' | '\u{2010}' | '\u{2011}' | '\u{2013}')
}

/// Digits whose sum, each multiplied by 10 for the first down to 1 for the last, is a multiple of 11. An `X` is worth
/// 10, as the last only.
fn is_isbn_10(text: &str) -> bool {
    let mut sum = 0;
    for (weight, character) in (1..=10).rev().zip(text.chars()) {
        let digit = match character {
            'X' if weight == 1 => 10,
            _ => match character.to_digit(10) {
                Some(digit) => digit,
                None => return false,
            },
        };
        sum += weight * digit;
    }

    sum % 11 == 0
}

/// Digits whose sum, every second one from the right multiplied by 3, is a multiple of 10: ISBN-13, UPC and EAN.
fn is_gtin(text: &str) -> bool {
    let mut sum = 0;
    for (character, weight) in text.chars().rev().zip([1, 3].into_iter().cycle()) {
        let Some(digit) = character.to_digit(10) else {
            return false;
        };
        sum += weight * digit;
    }

    sum % 10 == 0
}
