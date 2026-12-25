//! The dates of a property, only as precise as they were entered: a year, a month or a day. `resources/js/lib/dates.ts`
//! reads and shows them the same way; both are tested against `tests/fixtures/dates.json`.

use std::fmt;

use laravel::prelude::*;
use laravel::time::civil;
use serde::{Deserialize, Serialize};

use crate::models::Locale;

/// The last part of a date that is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DatePrecision {
    Year,
    Month,
    Day,
}

impl DatePrecision {
    /// The error of a date that has another precision.
    pub(super) fn error(self) -> &'static str {
        match self {
            Self::Year => "errors.date_year",
            Self::Month => "errors.date_month",
            Self::Day => "errors.date_day",
        }
    }
}

/// A date from the year 1 to the year 9999, stored in the ISO 8601 format cut to its precision: `1965`, `1965-08` or
/// `1965-08-01`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartialDate {
    /// The first day that it covers.
    first: civil::Date,
    precision: DatePrecision,
}

const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MONTHS_FR: [&str; 12] = [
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

impl PartialDate {
    /// The date as it's stored, or `None` when it's written another way or doesn't exist.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('-');
        let year = number(parts.next()?, 4)?;
        let month = parts.next().map(|month| number(month, 2));
        let day = parts.next().map(|day| number(day, 2));
        if year == 0 || parts.next().is_some() {
            return None;
        }

        let precision = match (month, day) {
            (_, Some(_)) => DatePrecision::Day,
            (Some(_), None) => DatePrecision::Month,
            (None, None) => DatePrecision::Year,
        };
        let part = |part: Option<Option<i16>>| i8::try_from(part.unwrap_or(Some(1))?).ok();

        Some(Self {
            first: civil::Date::new(year, part(month)?, part(day)?).ok()?,
            precision,
        })
    }

    pub fn precision(self) -> DatePrecision {
        self.precision
    }

    /// The date in words, like “August 1, 1965” or « 1er août 1965 ».
    pub fn show(self, locale: Locale) -> String {
        let (year, month, day) = (self.first.year(), self.first.month(), self.first.day());
        let months = match locale {
            Locale::En => MONTHS_EN,
            Locale::Fr => MONTHS_FR,
        };
        let month = months[usize::from(month.unsigned_abs()) - 1];

        match (self.precision, locale) {
            (DatePrecision::Year, _) => year.to_string(),
            (DatePrecision::Month, _) => format!("{month} {year}"),
            (DatePrecision::Day, Locale::En) => format!("{month} {day}, {year}"),
            (DatePrecision::Day, Locale::Fr) if day == 1 => format!("1er {month} {year}"),
            (DatePrecision::Day, Locale::Fr) => format!("{day} {month} {year}"),
        }
    }
}

/// A number of exactly `length` digits.
fn number(digits: &str, length: usize) -> Option<i16> {
    let is_valid = digits.len() == length && digits.bytes().all(|digit| digit.is_ascii_digit());

    is_valid.then(|| digits.parse().ok()).flatten()
}

/// As it's stored.
impl fmt::Display for PartialDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = (self.first.year(), self.first.month(), self.first.day());

        match self.precision {
            DatePrecision::Year => write!(formatter, "{year:04}"),
            DatePrecision::Month => write!(formatter, "{year:04}-{month:02}"),
            DatePrecision::Day => write!(formatter, "{year:04}-{month:02}-{day:02}"),
        }
    }
}
