//! The filters of a list of items or entities, one for each filterable property of their type, as its address holds
//! them. Items and entities keep their values the same way, so the conditions are the same for both.

use std::collections::{BTreeMap, HashMap};

use laravel::db::{self, Condition, col};
use laravel::model::Column;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value, json};

use crate::models::activity_filters::limits;
use crate::models::rules::searched_number;
use crate::models::{Entity, LinkedEntities, LinkedEntity, PartialDate, PropertyKind, TypeProperty};

/// How the filter of a number or a date starts, before the user changes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NumberFilter {
    /// One value.
    #[default]
    Exactly,
    /// From a value, to another one, or both.
    Between,
}

/// The filters of an address, by the slug of their property, like `?filters[year]=1965`,
/// `?filters[year][from]=1960&filters[year][to]=1969`, `?filters[bought]=2025`, `?filters[bought][from]=2025-03`,
/// `?filters[read]=yes`, `?filters[author]=<id>`, or `?filters[year][is]=empty` for any of them.
#[laravel::query]
pub struct SentFilters {
    #[default]
    filters: Map<String, Value>,
    /// The id of the view chosen, like `?view=<id>`. A text, since an invalid one is ignored, never an error.
    view: Option<String>,
}

impl SentFilters {
    pub(super) fn view(&self) -> Option<Ulid> {
        self.view.as_ref()?.parse().ok()
    }
}

/// Filters without a view, by the slug of their property.
impl From<Map<String, Value>> for SentFilters {
    fn from(filters: Map<String, Value>) -> Self {
        Self { filters, view: None }
    }
}

/// Filters as a view keeps them: by the id of their property, which outlives a change of its slug, as the address has
/// them.
pub type StoredFilters = BTreeMap<Ulid, Value>;

/// The dates of the items that an AI assistant looks for: the pages have no such filters.
#[derive(Debug, Default)]
pub struct DateFilters {
    pub added: Days,
    pub edited: Days,
}

/// From a day to another one, both included and either of which can be missing, in UTC, the application's time zone.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Days {
    from: Option<Date>,
    to: Option<Date>,
}

impl Days {
    /// Whether the calendar and the database hold both days: another one would be left out of the search.
    pub fn is_usable(&self) -> bool {
        [self.from, self.to]
            .into_iter()
            .flatten()
            .all(|day| limits(day, &TimeZone::UTC).is_some())
    }

    pub(super) fn condition<M>(&self, column: Column<M, Timestamp>) -> Option<Condition> {
        let start = self
            .from
            .and_then(|day| limits(day, &TimeZone::UTC))
            .map(|(start, _)| start);
        let end = self.to.and_then(|day| limits(day, &TimeZone::UTC)).map(|(_, end)| end);
        let (from, to) = (start.map(|start| column.ge(start)), end.map(|end| column.lt(end)));

        match (from, to) {
            (Some(from), Some(to)) => Some(from & to),
            (from, to) => from.or(to),
        }
    }
}

/// The filters that a list applies: an item or an entity must match them all.
#[derive(Debug, Default)]
pub struct PropertyFilters {
    filters: Vec<PropertyFilter>,
    /// The entities that the filters look for, by id, for the page to name them.
    entities: LinkedEntities,
}

#[derive(Debug)]
struct PropertyFilter {
    property: Ulid,
    slug: String,
    /// The type of the entities it links to, if it does.
    entity_type: Option<Ulid>,
    /// Whether the texts are stored without the spaces and hyphens they show.
    is_formatted: bool,
    wanted: Wanted,
}

#[derive(Debug)]
enum Wanted {
    Containing(String),
    Exactly(i64),
    Between {
        from: Option<i64>,
        to: Option<i64>,
    },
    Boolean(bool),
    /// A date, or a more precise one within it.
    Within(PartialDate),
    /// From the first day of a date to the last one of another, both included.
    During {
        from: Option<PartialDate>,
        to: Option<PartialDate>,
    },
    LinkedTo(Ulid),
    /// No value.
    Empty,
    /// Any value, `0` and **No** included.
    Filled,
}

/// The most characters of a text to look for.
const SEARCH_LENGTH: usize = 255;

impl Wanted {
    /// What an address asks of a property of this kind, or `None` when it makes no sense. A new kind decides whether it
    /// can have a filter.
    fn read(kind: PropertyKind, sent: &Value) -> Option<Self> {
        match (kind, sent.get("is").and_then(Value::as_str)) {
            (_, Some("empty")) => return Some(Self::Empty),
            // A yes/no that has a value is **Yes** or **No**, which have their own filters.
            (PropertyKind::Boolean, Some("filled")) => return None,
            (_, Some("filled")) => return Some(Self::Filled),
            _ => {}
        }

        match (kind, sent) {
            (PropertyKind::Text | PropertyKind::LongText, Value::String(text)) => {
                let text = text.trim();
                // PostgreSQL takes no NUL character.
                let is_valid = !text.is_empty() && !text.contains('\0') && text.chars().count() <= SEARCH_LENGTH;

                is_valid.then(|| Self::Containing(text.to_owned()))
            }
            (PropertyKind::Number, Value::String(_)) => number(Some(sent)).map(Self::Exactly),
            (PropertyKind::Number, Value::Object(limits)) => {
                let (from, to) = (number(limits.get("from")), number(limits.get("to")));

                (from.is_some() || to.is_some()).then_some(Self::Between { from, to })
            }
            (PropertyKind::Boolean, Value::String(choice)) => match choice.as_str() {
                "yes" => Some(Self::Boolean(true)),
                "no" => Some(Self::Boolean(false)),
                _ => None,
            },
            (PropertyKind::Date, Value::String(_)) => date(Some(sent)).map(Self::Within),
            (PropertyKind::Date, Value::Object(limits)) => {
                let (from, to) = (date(limits.get("from")), date(limits.get("to")));

                (from.is_some() || to.is_some()).then_some(Self::During { from, to })
            }
            (PropertyKind::Entity, Value::String(id)) => id.parse().ok().map(Self::LinkedTo),
            (
                PropertyKind::Text
                | PropertyKind::LongText
                | PropertyKind::Number
                | PropertyKind::Boolean
                | PropertyKind::Date
                | PropertyKind::Url
                | PropertyKind::Entity
                | PropertyKind::Gallery
                | PropertyKind::Item,
                _,
            ) => None,
        }
    }

    /// The entity it looks for, if it does.
    fn entity(&self) -> Option<Ulid> {
        match self {
            Self::LinkedTo(entity) => Some(*entity),
            _ => None,
        }
    }

    /// The same as the address holds it.
    fn sent(&self) -> Value {
        match self {
            Self::Containing(text) => json!(text),
            Self::Exactly(number) => json!(number.to_string()),
            Self::Between { from, to } => ends(*from, *to),
            Self::Within(date) => json!(date.to_string()),
            Self::During { from, to } => ends(*from, *to),
            Self::Boolean(yes) => json!(if *yes { "yes" } else { "no" }),
            Self::LinkedTo(entity) => json!(entity.to_string()),
            Self::Empty => json!({ "is": "empty" }),
            Self::Filled => json!({ "is": "filled" }),
        }
    }
}

/// The limits of a range, without the one that is missing.
fn ends(from: Option<impl ToString>, to: Option<impl ToString>) -> Value {
    let (from, to) = (from.map(|from| from.to_string()), to.map(|to| to.to_string()));

    [("from", from), ("to", to)]
        .into_iter()
        .filter_map(|(end, limit)| Some((end.to_owned(), json!(limit?))))
        .collect::<Map<_, _>>()
        .into()
}

fn date(sent: Option<&Value>) -> Option<PartialDate> {
    PartialDate::parse(sent?.as_str()?.trim())
}

fn number(sent: Option<&Value>) -> Option<i64> {
    sent?.as_str()?.trim().parse().ok()
}

impl PropertyFilters {
    /// The filters that the address `sent` for these `properties`. What names no property, names one that isn't
    /// filterable or makes no sense is left out, never an error, so that a bookmark outlives a change of the type; so
    /// is an entity that is gone, or of another type than its property's.
    pub async fn read(sent: &SentFilters, properties: &[impl TypeProperty]) -> laravel::Result<Self> {
        let wanted = PropertyFilter::read_all(properties, |property| sent.filters.get(property.slug()));
        let mut read = Self::with_entities(vec![wanted]).await?;

        Ok(read.pop().unwrap_or_default())
    }

    /// The filters that each view `stored` for these `properties`, without those that `read` would leave out.
    pub(super) async fn read_stored(
        stored: &[&StoredFilters],
        properties: &[impl TypeProperty],
    ) -> laravel::Result<Vec<Self>> {
        let wanted = stored
            .iter()
            .map(|stored| PropertyFilter::read_all(properties, |property| stored.get(&property.id())))
            .collect();

        Self::with_entities(wanted).await
    }

    /// Each list of filters with the entities it looks for, in one query, without the filters whose entity is gone or of
    /// another type than its property's.
    async fn with_entities(lists: Vec<Vec<PropertyFilter>>) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Ulid> = lists
            .iter()
            .flatten()
            .filter_map(|filter| filter.wanted.entity())
            .collect();
        let entities = if ids.is_empty() {
            Vec::new()
        } else {
            Entity::query().filter(Entity::id.is_in(&ids)).get().await?
        };
        let entities: HashMap<Ulid, Entity> = entities.into_iter().map(|entity| (entity.id, entity)).collect();

        Ok(lists
            .into_iter()
            .map(|mut filters| {
                let mut named = LinkedEntities::default();
                filters.retain(|filter| {
                    let Some(id) = filter.wanted.entity() else {
                        return true;
                    };
                    let entity = entities
                        .get(&id)
                        .filter(|entity| Some(entity.entity_type_id) == filter.entity_type);
                    if let Some(entity) = entity {
                        named.insert(id, LinkedEntity::named(entity.title.clone()));
                    }

                    entity.is_some()
                });

                Self {
                    filters,
                    entities: named,
                }
            })
            .collect())
    }

    /// The same filters as a view keeps them.
    pub fn stored(&self) -> StoredFilters {
        self.filters
            .iter()
            .map(|filter| (filter.property, filter.wanted.sent()))
            .collect()
    }

    /// The condition of each filter, on the `values` of the items or the entities that a query reads.
    pub(super) fn conditions(&self) -> impl Iterator<Item = Condition> {
        self.filters.iter().map(PropertyFilter::condition)
    }

    /// The query string that asks for the same list, for the links to its other pages.
    pub fn query(&self) -> Vec<(String, String)> {
        let mut query = Vec::new();
        for filter in &self.filters {
            let name = format!("filters[{}]", filter.slug);
            match filter.wanted.sent() {
                Value::Object(parts) => query.extend(
                    parts
                        .iter()
                        .filter_map(|(part, sent)| Some((format!("{name}[{part}]"), sent.as_str()?.to_owned()))),
                ),
                sent => query.extend(sent.as_str().map(|sent| (name, sent.to_owned()))),
            }
        }

        query
    }

    /// Add the entities that the filters look for to those a page knows.
    pub fn name_entities(&mut self, linked: &mut LinkedEntities) {
        for (id, entity) in self.entities.drain() {
            linked.entry(id).or_insert(entity);
        }
    }
}

/// As the page receives them: by slug, like in the address.
impl Serialize for PropertyFilters {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.filters.iter().map(|filter| (&filter.slug, filter.wanted.sent())))
    }
}

impl PropertyFilter {
    /// The filters of the filterable `properties`, from what `sent` gives for each, without those that make no sense.
    fn read_all<'a, P: TypeProperty>(properties: &[P], sent: impl Fn(&P) -> Option<&'a Value>) -> Vec<Self> {
        properties
            .iter()
            .filter(|property| property.filterable())
            .filter_map(|property| {
                Some(Self {
                    property: property.id(),
                    slug: property.slug().to_owned(),
                    entity_type: property.entity_type(),
                    is_formatted: property.rules().is_some_and(|rules| rules.format.is_some()),
                    wanted: Wanted::read(property.kind(), sent(property)?)?,
                })
            })
            .collect()
    }

    fn condition(&self) -> Condition {
        let property = self.property.to_string();

        match &self.wanted {
            Wanted::Containing(text) => {
                let pattern = containing(text);
                let number = searched_number(text)
                    .filter(|_| self.is_formatted)
                    .map(|number| containing(&number));

                // Without a number, no second comparison: each one is slow.
                let matches = match number {
                    Some(number) => db::raw!(
                        r#"(("values" ->> {property}::text) COLLATE ignore_case_accents LIKE {pattern}
                            OR ("values" ->> {property}::text) COLLATE ignore_case_accents LIKE {number})"#
                    ),
                    None => db::raw!(r#"("values" ->> {property}::text) COLLATE ignore_case_accents LIKE {pattern}"#),
                };

                narrowed("search_key", text, matches)
            }
            Wanted::Exactly(number) => between(&property, Some(*number), Some(*number)).into(),
            Wanted::Between { from, to } => between(&property, *from, *to).into(),
            // A stored date starts with the less precise ones that it's in.
            Wanted::Within(date) => {
                let date = date.to_string();

                db::raw!(r#"starts_with("values" ->> {property}::text, {date}::text)"#).into()
            }
            Wanted::During { from, to } => overlapping(&property, *from, *to).into(),
            Wanted::Boolean(yes) => db::raw!(r#"("values" -> {property}::text) = to_jsonb({yes}::boolean)"#).into(),
            // The two shapes of a link, which the index on `values` finds: a plain id, and an object with or without
            // the value associated with the entity.
            Wanted::LinkedTo(entity) => {
                let entity = entity.to_string();

                db::raw!(
                    r#"("values" @> jsonb_build_object({property}::text, jsonb_build_array({entity}::text))
                        OR "values" @> jsonb_build_object(
                            {property}::text, jsonb_build_array(jsonb_build_object('entity', {entity}::text))
                        ))"#
                )
                .into()
            }
            Wanted::Empty => is_empty(&property).into(),
            Wanted::Filled => !is_empty(&property),
        }
    }
}

/// No value: an empty one is left out of `values`, but for a list that has lost its entities.
fn is_empty(property: &str) -> db::Raw {
    let property = property.to_owned();

    db::raw!(r#"COALESCE("values" -> {property}::text, 'null'::jsonb) IN ('null'::jsonb, '[]'::jsonb)"#)
}

/// A number from one limit to the other, both included. A value that isn't a number never matches.
fn between(property: &str, from: Option<i64>, to: Option<i64>) -> db::Raw {
    let property = property.to_owned();

    db::raw!(
        r#"CASE jsonb_typeof("values" -> {property}::text)
               WHEN 'number' THEN ("values" -> {property}::text)::numeric
                   BETWEEN COALESCE({from}::bigint, '-Infinity'::numeric) AND COALESCE({to}::bigint, 'Infinity'::numeric)
               ELSE FALSE
           END"#
    )
}

/// A date that covers a day of the period, so a year or a month matches when a part of it is in the period. The stored
/// texts are in the order of their dates once completed with the first or the last day they cover: a last day that the
/// month doesn't have, like February 31, still comes after its days and before the next month.
fn overlapping(property: &str, from: Option<PartialDate>, to: Option<PartialDate>) -> db::Raw {
    let property = property.to_owned();
    let (from, to) = (from.map(|date| date.to_string()), to.map(|date| date.to_string()));

    db::raw!(
        r#"(SELECT ({from}::text IS NULL
                       OR date || substr('9999-12-31', length(date) + 1)
                           >= {from}::text || substr('0000-01-01', length({from}::text) + 1))
                   AND ({to}::text IS NULL
                       OR date || substr('0000-01-01', length(date) + 1)
                           <= {to}::text || substr('9999-12-31', length({to}::text) + 1))
            FROM (SELECT ("values" ->> {property}::text) COLLATE "C" AS date) AS dates)"#
    )
}

/// The search itself when the index of the search keys can narrow it down, or `None` when every text must be compared:
/// the index needs three letters or digits, and the keys follow the collation only for the Latin, Greek and
/// Cyrillic letters. See `docs/items.md#speed`.
pub(super) fn indexed(search: &str) -> Option<&str> {
    let mut letters = search.chars().filter(|character| character.is_alphanumeric());
    let has_key = |letter: char| matches!(letter, '\0'..'\u{530}' | '\u{1E00}'..'\u{2000}');

    (letters.clone().count() >= 3 && letters.all(has_key)).then_some(search)
}

/// The condition `matches` of a search for a text, with the index of the `key` column to narrow it down when it can.
pub(super) fn narrowed(key: &'static str, search: &str, matches: impl Into<Condition>) -> Condition {
    match indexed(search) {
        Some(search) => col(key).like_case_sensitive(db::raw!("'%' || search_key({search}) || '%'")) & matches,
        None => matches.into(),
    }
}

/// Whether the stored title of an item or an entity has `search` in it, ignoring case and accents, and the hyphens
/// around the digits of a number; `None` without a search.
pub(super) fn titled(search: &str) -> Option<Condition> {
    // A title shows an ISBN with hyphens, but a card copies its digits only.
    let number = searched_number(search).map(|number| containing(&number));
    let search = search.trim();
    let pattern = containing(search);

    (!search.is_empty()).then(|| {
        let matches = db::raw!(
            "(title COLLATE ignore_case_accents LIKE {pattern} \
             OR replace(title, '-', '') COLLATE ignore_case_accents LIKE {number})"
        );

        narrowed("title_key", search, matches)
    })
}

/// The `LIKE` pattern of the texts that have `search` in them, whose own wildcards are ordinary characters.
pub(super) fn containing(search: &str) -> String {
    let search = search.replace('\\', r"\\").replace('%', r"\%").replace('_', r"\_");

    format!("%{search}%")
}
