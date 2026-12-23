//! Where the hyphens of an ISBN go. An ISBN is made of a prefix, a registration group (a country or a language), a
//! publisher, a title and a check digit. The lengths of the middle three come from a table that the International ISBN
//! Agency keeps changing: `actions::isbn_table` updates it. `resources/js/lib/isbn.ts` splits an ISBN with the same
//! table; both are tested against `tests/fixtures/text-formats.json`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use laravel::db;
use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// The ranges of each registration group, by its prefix and its digits, like `978-2`. A range goes from its first number,
/// on 7 digits, to the next range, and has the length of its publishers: 0 when the agency hasn't assigned it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct IsbnRanges(BTreeMap<String, Vec<(u32, usize)>>);

/// The most digits of a registration group.
const LONGEST_GROUP: usize = 5;

/// The digits of a group, a publisher and a title together.
const DIGITS: usize = 9;

/// The digits that ranges are written on.
const RANGE_DIGITS: usize = 7;

/// The last number of a range that ends a group.
const LAST: u32 = 9_999_999;

/// A range as the agency publishes it, its last number included.
pub struct IsbnRange {
    pub first: u32,
    pub last: u32,
    pub publisher_length: usize,
}

impl IsbnRanges {
    /// The table in the database, or the one Omnia ships with while there is none.
    pub async fn current() -> laravel::Result<Self> {
        let table = IsbnTable::query().first().await?;

        Ok(table.map_or_else(|| Shipped::table().ranges.clone(), |table| table.ranges))
    }

    /// The table Omnia ships with.
    pub fn shipped() -> &'static Self {
        &Shipped::table().ranges
    }

    /// The table of these groups, or `None` when they can't be right: without any group, or with one that isn't a group,
    /// that is there twice or that starts another, or with ranges out of order or that leave no digit to the title.
    pub fn of(groups: Vec<(String, Vec<IsbnRange>)>) -> Option<Self> {
        let count = groups.len();
        let mut table = BTreeMap::new();
        for (prefix, ranges) in groups {
            let starts = starts(group_length(&prefix)?, &ranges)?;
            table.insert(prefix, starts);
        }

        let is_ambiguous = |prefix: &String| {
            table
                .keys()
                .any(|other| other != prefix && other.starts_with(prefix.as_str()))
        };
        let is_right = count > 0 && table.len() == count && !table.keys().any(is_ambiguous);

        is_right.then_some(Self(table))
    }

    /// The parts of an ISBN of 10 or 13 digits, as it's stored, or `None` when the table doesn't have its range or the
    /// agency hasn't assigned it.
    pub(super) fn split<'a>(&self, isbn: &'a str) -> Option<Vec<&'a str>> {
        let (prefix, number) = isbn.split_at_checked(isbn.len().checked_sub(DIGITS + 1)?)?;
        let (digits, check) = number.split_at_checked(DIGITS)?;
        let table = if prefix.is_empty() { "978" } else { prefix };

        let (group, rest, ranges) = (1..=LONGEST_GROUP).find_map(|length| {
            let (group, rest) = digits.split_at_checked(length)?;

            Some((group, rest, self.0.get(&format!("{table}-{group}"))?))
        })?;
        let number: u32 = format!("{rest:0<RANGE_DIGITS$}").get(..RANGE_DIGITS)?.parse().ok()?;
        let (_, length) = ranges.iter().rfind(|(first, _)| *first <= number)?;
        if *length == 0 {
            return None;
        }
        let (publisher, title) = rest.split_at_checked(*length)?;

        let parts = [prefix, group, publisher, title, check];
        Some(parts.into_iter().filter(|part| !part.is_empty()).collect())
    }
}

/// How many digits a group like `978-2` has, or `None` when it isn't one.
fn group_length(prefix: &str) -> Option<usize> {
    let (ean, group) = prefix.split_once('-')?;
    let is_group = matches!(ean, "978" | "979")
        && (1..=LONGEST_GROUP).contains(&group.len())
        && group.bytes().all(|digit| digit.is_ascii_digit());

    is_group.then_some(group.len())
}

/// The first number of each range with the length of its publishers. What is between two ranges isn't assigned, and
/// neighbours with the same length are one.
fn starts(group_length: usize, ranges: &[IsbnRange]) -> Option<Vec<(u32, usize)>> {
    let mut starts: Vec<(u32, usize)> = Vec::new();
    let mut add = |first, length| {
        if starts.last().is_none_or(|(_, last)| *last != length) {
            starts.push((first, length));
        }
    };

    let mut next = 0;
    for range in ranges {
        let leaves_a_title = range.publisher_length < DIGITS - group_length;
        if range.first < next || range.last < range.first || range.last > LAST || !leaves_a_title {
            return None;
        }
        if range.first > next {
            add(next, 0);
        }
        add(range.first, range.publisher_length);
        next = range.last + 1;
    }
    if next <= LAST {
        add(next, 0);
    }

    Some(starts)
}

/// The table of the last update, in a single row; there is none before the first one.
#[model(table = "isbn_ranges")]
pub struct IsbnTable {
    pub id: i64,
    pub ranges: IsbnRanges,
    /// The date of the agency's file it comes from.
    pub published_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl IsbnTable {
    const ROW: i64 = 1;

    /// The date of the agency's file that the table in use comes from, shipped or not.
    pub fn date(stored: Option<&Self>) -> Timestamp {
        stored.map_or_else(|| Shipped::table().published_at, |table| table.published_at)
    }

    /// What tells the table in use from any other, without reading it: when it was replaced, or the date of the one
    /// Omnia ships with.
    pub async fn version() -> laravel::Result<i64> {
        let replaced_at: Option<Timestamp> = Self::query().max(Self::updated_at).await?;

        Ok(replaced_at
            .unwrap_or_else(|| Shipped::table().published_at)
            .as_microsecond())
    }

    pub async fn replace(ranges: IsbnRanges, published_at: Timestamp) -> laravel::Result<()> {
        let table = create!(Self {
            ranges,
            published_at,
            ..
        });
        Self::update_or_create(Self::id.eq(Self::ROW), table).await?;

        Ok(())
    }
}

/// The copy of the table that Omnia ships with: see `docs/item-types.md` to refresh it.
#[derive(Deserialize)]
struct Shipped {
    published_at: Timestamp,
    ranges: IsbnRanges,
}

impl Shipped {
    fn table() -> &'static Self {
        static TABLE: LazyLock<Shipped> = LazyLock::new(|| {
            serde_json::from_str(include_str!("../../resources/isbn-ranges.json")).expect("the shipped table is valid")
        });

        &TABLE
    }
}
