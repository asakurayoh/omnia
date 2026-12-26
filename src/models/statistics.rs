//! What a user's items say in numbers, for the **Statistics** page. Every query keeps to the items of one user.

use std::collections::BTreeMap;

use laravel::db;
use laravel::str::Ulid;
use laravel::task;
use laravel::time::Timestamp;
use laravel::time::civil::{self, Date};
use serde::Serialize;

use crate::models::{Item, ItemType, ItemTypeProperty, PropertyKind, User};
use crate::support::time_zones;

/// How many charts of a page are counted at the same time: each reads all the items.
const QUERIES_AT_ONCE: usize = 4;

/// The most ranges of a chart.
const MOST_RANGES: i128 = 10;

/// How many entities a property shows at first, then how many more each time.
const FIRST_ENTITIES: u32 = 5;
const MORE_ENTITIES: u32 = 10;

/// How many items are in a range of numbers, years or months, both ends included. The ends are texts, since a number
/// can be larger than the page can count: a month is `2026-12`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Range {
    from: String,
    to: String,
    count: u64,
}

impl Range {
    fn new((from, to): (i128, i128), count: u64) -> Self {
        Self {
            from: from.to_string(),
            to: to.to_string(),
            count,
        }
    }
}

/// The ranges, both ends included, that hold the numbers from `min` to `max`: of the smallest width among 1, 2, 5, 10,
/// 20, 50… that gives at most 10 of them, each starting at a multiple of its width.
fn round_ranges(min: i128, max: i128) -> Vec<(i128, i128)> {
    let mut power = 1;
    let width = loop {
        let fits = |width: &i128| max.div_euclid(*width) - min.div_euclid(*width) < MOST_RANGES;
        if let Some(width) = [power, 2 * power, 5 * power].into_iter().find(fits) {
            break width;
        }
        power *= 10;
    };

    (min.div_euclid(width)..=max.div_euclid(width))
        .map(|index| (index * width, (index + 1) * width - 1))
        .collect()
}

/// The ranges of numbers, given how many items have each. An empty one between two others keeps its place.
fn ranges_of(counts: &BTreeMap<i64, u64>) -> Vec<Range> {
    let (Some((min, _)), Some((max, _))) = (counts.first_key_value(), counts.last_key_value()) else {
        return Vec::new();
    };
    let mut ranges: Vec<_> = round_ranges((*min).into(), (*max).into())
        .into_iter()
        .map(|range| (range, 0))
        .collect();
    let mut index = 0;
    for (number, count) in counts {
        while i128::from(*number) > ranges[index].0.1 {
            index += 1;
        }
        ranges[index].1 += count;
    }

    ranges
        .into_iter()
        .map(|(range, count)| Range::new(range, count))
        .collect()
}

/// What the address asks of the items added. A value that makes no sense is ignored, never an error.
#[laravel::query]
pub struct AddedFilters {
    /// A year, or `all`; the last 12 months without it.
    #[validate(max_length(8))]
    period: Option<String>,
    /// The time zone of the months, like `America/Toronto`; UTC without it.
    #[validate(max_length(64))]
    tz: Option<String>,
}

/// How many items the user added over a period: those that are still there.
#[derive(Serialize)]
pub struct Added {
    /// A year or `all`, or `None` for the last 12 months.
    period: Option<String>,
    /// The time zone of the months, if the address has one.
    tz: Option<String>,
    /// The years to choose from: from the current one back to that of the user's first item, of any type.
    years: Vec<i16>,
    /// A month each, a year each, or a range of years each.
    columns: Vec<Range>,
}

impl Added {
    pub async fn of(user: &User, item_type: Option<Ulid>, filters: AddedFilters) -> laravel::Result<Self> {
        let tz = filters.tz.filter(|name| time_zones::exists(name));
        let time_zone = time_zones::named(tz.as_deref());
        let today = laravel::now().with_time_zone(time_zone.clone()).date();
        let first: Option<Timestamp> = Item::query()
            .filter(Item::user_id.eq(user.id))
            .min(Item::created_at)
            .await?;
        let first_year = first.map_or(today.year(), |first| {
            first.to_zoned_datetime(time_zone.clone()).year().min(today.year())
        });
        let years: Vec<i16> = (first_year..=today.year()).rev().collect();

        let year = filters
            .period
            .as_deref()
            .and_then(|period| period.parse().ok())
            .filter(|year| years.contains(year));
        let (period, periods) = match year {
            Some(year) => (Some(year.to_string()), months(year, 1)),
            None if filters.period.as_deref() == Some("all") => (filters.period, year_ranges(first_year, today.year())),
            // Those that follow the current month, a year ago.
            None => (None, months(today.year() - 1, today.month() + 1)),
        };

        let starts: Vec<Timestamp> = periods
            .iter()
            .map(|period| period.start)
            .chain(periods.last().map(|period| period.end))
            .filter_map(|day| time_zones::start_of(day, &time_zone))
            .collect();
        let counts = counts_between(user, item_type, &starts).await?;
        let columns = (1..)
            .zip(periods)
            .map(|(column, Period { from, to, .. })| Range {
                from,
                to,
                count: counts.get(&column).copied().unwrap_or(0),
            })
            .collect();

        Ok(Self {
            period,
            tz,
            years,
            columns,
        })
    }
}

/// A column of the items added, from the day `start` to the one before `end`.
struct Period {
    start: Date,
    end: Date,
    from: String,
    to: String,
}

/// Twelve months, from the one of this `year` and this number, where 13 is January of the next year.
fn months(year: i16, first: i8) -> Vec<Period> {
    let month = |number: i8| civil::date(year + i16::from((number - 1) / 12), (number - 1) % 12 + 1, 1);

    (first..first + 12)
        .map(|number| {
            let start = month(number);
            let name = start.strftime("%Y-%m").to_string();

            Period {
                start,
                end: month(number + 1),
                from: name.clone(),
                to: name,
            }
        })
        .collect()
}

/// The years from `first` to `last`, one by one, or in round ranges beyond 10.
fn year_ranges(first: i16, last: i16) -> Vec<Period> {
    let january = |year: i128| civil::date(i16::try_from(year).unwrap_or(i16::MAX).clamp(1, 9999), 1, 1);

    round_ranges(first.into(), last.into())
        .into_iter()
        .map(|(from, to)| Period {
            start: january(from),
            end: january(to + 1),
            from: from.to_string(),
            to: to.to_string(),
        })
        .collect()
}

/// How many items the user added between each of `starts` and the next one, by its position from 1; the last only ends
/// the one before. Only periods with items are there.
async fn counts_between(
    user: &User,
    item_type: Option<Ulid>,
    starts: &[Timestamp],
) -> laravel::Result<BTreeMap<i32, u64>> {
    let (Some(first), Some(end)) = (starts.first(), starts.last()) else {
        return Ok(BTreeMap::new());
    };
    let item_type = item_type.map(|id| id.to_string());
    let rows = db::query!(
        r#"SELECT width_bucket(created_at, ARRAY[{...starts}]::timestamptz[]) AS "column", COUNT(*) AS count
           FROM items
           WHERE user_id = {user.id}
               AND ({item_type}::text IS NULL OR item_type_id = {item_type})
               AND created_at >= {first} AND created_at < {end}
           GROUP BY 1"#
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| Ok((row.try_get("column")?, row.try_get::<i64>("count")?.unsigned_abs())))
        .collect()
}

/// What the user's items of a type say about one of its properties.
#[derive(Serialize)]
pub struct PropertyChart {
    id: Ulid,
    label: String,
    /// The type of the entities it links to, to name those without a title.
    entity_type_id: Option<Ulid>,
    #[serde(flatten)]
    chart: Chart,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Chart {
    Entity(FrequentEntities),
    Number {
        ranges: Vec<Range>,
    },
    /// By year: every date has one, whatever its precision.
    Date {
        ranges: Vec<Range>,
    },
    Boolean {
        yes: u64,
        no: u64,
        not_set: u64,
    },
}

impl PropertyChart {
    /// The charts of the properties of `item_type` that suit one, in its order. One that none of the user's items has
    /// a value for isn't there.
    pub async fn of(user: &User, mut item_type: ItemType) -> laravel::Result<Vec<Self>> {
        item_type.load(ItemType::properties_in_order()).await?;

        let charts = task::map(item_type.properties.iter(), QUERIES_AT_ONCE, async |property| {
            let chart = Chart::of(user, property).await?;

            Ok::<_, laravel::Error>(chart.map(|chart| Self {
                id: property.id,
                label: property.label.clone(),
                entity_type_id: property.entity_type_id,
                chart,
            }))
        })
        .await?;

        Ok(charts.into_iter().flatten().collect())
    }
}

impl Chart {
    /// `None` without a value to show, or for a kind that suits no chart. A new kind decides it.
    async fn of(user: &User, property: &ItemTypeProperty) -> laravel::Result<Option<Self>> {
        Ok(match property.kind {
            PropertyKind::Entity => {
                let entities = FrequentEntities::first(user, property).await?;
                (!entities.entities.is_empty()).then_some(Self::Entity(entities))
            }
            PropertyKind::Number => {
                let ranges = ranges_of(&number_counts(user, property).await?);
                (!ranges.is_empty()).then_some(Self::Number { ranges })
            }
            PropertyKind::Date => {
                let ranges = ranges_of(&number_counts(user, property).await?);
                (!ranges.is_empty()).then_some(Self::Date { ranges })
            }
            PropertyKind::Boolean => boolean_counts(user, property).await?,
            PropertyKind::Text
            | PropertyKind::LongText
            | PropertyKind::Url
            | PropertyKind::Gallery
            | PropertyKind::Item => None,
        })
    }
}

/// How many of the user's items have each number, or a date in each year: the four digits that every date starts with.
async fn number_counts(user: &User, property: &ItemTypeProperty) -> laravel::Result<BTreeMap<i64, u64>> {
    let (id, item_type) = (property.id.to_string(), property.item_type_id);
    let is_date = property.kind == PropertyKind::Date;
    let rows = db::query!(
        r#"SELECT (CASE WHEN {is_date} THEN LEFT(value, 4) ELSE value END)::bigint AS number, COUNT(*) AS count
           FROM (
               SELECT "values" ->> {id}::text AS value
               FROM items
               WHERE user_id = {user.id} AND item_type_id = {item_type}
           ) AS items
           WHERE value IS NOT NULL
           GROUP BY 1"#
    )
    .select()
    .await?;

    rows.iter()
        .map(|row| Ok((row.try_get("number")?, row.try_get::<i64>("count")?.unsigned_abs())))
        .collect()
}

/// How many of the user's items say yes, no or nothing, unless none says anything.
async fn boolean_counts(user: &User, property: &ItemTypeProperty) -> laravel::Result<Option<Chart>> {
    let (id, item_type) = (property.id.to_string(), property.item_type_id);
    let rows = db::query!(
        r#"SELECT "values" ->> {id}::text AS answer, COUNT(*) AS count
           FROM items
           WHERE user_id = {user.id} AND item_type_id = {item_type}
           GROUP BY 1"#
    )
    .select()
    .await?;

    let (mut yes, mut no, mut not_set) = (0, 0, 0);
    for row in rows {
        let answer: Option<String> = row.try_get("answer")?;
        let count = row.try_get::<i64>("count")?.unsigned_abs();
        match answer.as_deref() {
            Some("true") => yes += count,
            Some("false") => no += count,
            _ => not_set += count,
        }
    }

    Ok((yes + no > 0).then_some(Chart::Boolean { yes, no, not_set }))
}

/// Entities that the user's items link to through a property, the most frequent first, then in alphabetical order.
#[derive(Serialize)]
pub struct FrequentEntities {
    entities: Vec<FrequentEntity>,
    has_more: bool,
}

#[derive(Serialize, db::FromRow)]
struct FrequentEntity {
    id: Ulid,
    title: Option<String>,
    /// How many items link to it, each counted once.
    count: i64,
}

impl FrequentEntities {
    async fn first(user: &User, property: &ItemTypeProperty) -> laravel::Result<Self> {
        Self::load(user, property, 0, FIRST_ENTITIES).await
    }

    /// Those that follow the first `offset` ones.
    pub async fn after(user: &User, property: &ItemTypeProperty, offset: u32) -> laravel::Result<Self> {
        Self::load(user, property, offset, MORE_ENTITIES).await
    }

    /// A link is an entity's id, or an object with it: see [`crate::models::Link`]. An item can have several to the
    /// same one.
    async fn load(user: &User, property: &ItemTypeProperty, offset: u32, limit: u32) -> laravel::Result<Self> {
        let (id, item_type) = (property.id.to_string(), property.item_type_id);
        // One more says whether others follow. Only the entities as frequent as the last one asked for need their titles:
        // subqueries find each by its id, while PostgreSQL, which can't guess how many tie, could join them slowly.
        let rows = i64::from(limit) + 1;
        let last = i64::from(offset) + rows;
        let offset = i64::from(offset);
        let mut entities: Vec<FrequentEntity> = db::query!(
            r#"SELECT entity AS id, (SELECT title FROM entities WHERE entities.id = entity) AS title, count
               FROM (
                   SELECT COALESCE(link ->> 'entity', link #>> '{{}}') AS entity, COUNT(DISTINCT items.id) AS count
                   FROM items
                   CROSS JOIN LATERAL jsonb_array_elements(
                       CASE jsonb_typeof("values" -> {id}::text)
                           WHEN 'array' THEN "values" -> {id}::text
                           ELSE '[]'
                       END
                   ) AS link
                   WHERE user_id = {user.id} AND item_type_id = {item_type}
                   GROUP BY 1
                   ORDER BY 2 DESC
                   FETCH FIRST ({last}::bigint) ROWS WITH TIES
               ) AS used
               ORDER BY count DESC, (SELECT sort_title FROM entities WHERE entities.id = entity), id
               LIMIT {rows} OFFSET {offset}"#
        )
        .select_as()
        .await?;
        let has_more = entities.len() > limit as usize;
        entities.truncate(limit as usize);

        Ok(Self { entities, has_more })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_in_round_ranges_of_the_smallest_width_that_gives_at_most_10() {
        for (min, max, count, first, last) in [
            (1950, 2023, 8, (1950, 1959), (2020, 2029)),
            (80, 900, 10, (0, 99), (900, 999)),
            (1, 5, 5, (1, 1), (5, 5)),
            (7, 7, 1, (7, 7), (7, 7)),
            (1, 10, 10, (1, 1), (10, 10)),
            (1, 11, 6, (0, 1), (10, 11)),
            (0, 20, 5, (0, 4), (20, 24)),
            (-15, 3, 10, (-16, -15), (2, 3)),
        ] {
            let ranges = round_ranges(min, max);
            assert_eq!(
                (ranges.len(), ranges[0], ranges[ranges.len() - 1]),
                (count, first, last)
            );
        }
    }

    #[test]
    fn the_largest_numbers_have_ranges_too() {
        let ranges = round_ranges(i64::MIN.into(), i64::MAX.into());

        assert!(ranges.len() <= 10);
        assert!(ranges[0].0 <= i64::MIN.into() && ranges[ranges.len() - 1].1 >= i64::MAX.into());
    }

    #[test]
    fn an_empty_range_between_two_others_keeps_its_place() {
        let counts = BTreeMap::from([(1965, 2), (1969, 1), (1984, 4), (1990, 1), (2001, 3)]);
        let ranges: Vec<_> = ranges_of(&counts)
            .into_iter()
            .map(|Range { from, count, .. }| (from, count))
            .collect();

        assert_eq!(
            ranges,
            [
                ("1965", 3),
                ("1970", 0),
                ("1975", 0),
                ("1980", 4),
                ("1985", 0),
                ("1990", 1),
                ("1995", 0),
                ("2000", 3)
            ]
            .map(|(from, count)| (from.to_owned(), count))
        );
        assert!(ranges_of(&BTreeMap::new()).is_empty());
    }

    #[test]
    fn a_year_after_december_starts_in_january() {
        let months = months(2026, 13);

        assert_eq!(
            (months[0].from.as_str(), months[11].from.as_str()),
            ("2027-01", "2027-12")
        );
        assert_eq!(months[11].end, civil::date(2028, 1, 1));
    }
}
