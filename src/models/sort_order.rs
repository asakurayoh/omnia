//! The order of a list of items or entities: by title, by the date they were added, or by a sortable property of their
//! type. Items and entities keep their values the same way, so the order is the same for both.

use laravel::db::{self, AssertSqlSafe, Builder, Expr, IntoExpr, Order};
use laravel::prelude::*;
use laravel::str::Ulid;
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};

use crate::models::{PropertyKind, TypeProperty};

/// How many items, or entities, a page of a list has.
pub(super) const PER_PAGE: u64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

impl SortDirection {
    fn name(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }

    fn parse(name: &str) -> Option<Self> {
        [Self::Asc, Self::Desc]
            .into_iter()
            .find(|direction| direction.name() == name)
    }
}

/// The order of an address, like `?sort=year&direction=desc`. Texts, since an invalid one is left out, never an error.
#[laravel::query]
pub struct SentOrder {
    sort: Option<String>,
    direction: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SortBy {
    Created,
    /// By title, then by subtitle.
    Title,
    Property {
        id: Ulid,
        slug: String,
        label: String,
        kind: PropertyKind,
    },
}

const CREATED: &str = "created";
const TITLE: &str = "title";

/// Before the slug of a property that has the name of a fixed choice: a slug never has an underscore.
const PROPERTY: &str = "property_";

impl SortBy {
    /// What the address calls it.
    fn name(&self) -> String {
        match self {
            Self::Created => CREATED.to_owned(),
            Self::Title => TITLE.to_owned(),
            Self::Property { slug, .. } if [CREATED, TITLE].contains(&slug.as_str()) => format!("{PROPERTY}{slug}"),
            Self::Property { slug, .. } => slug.clone(),
        }
    }

    /// What the database calls it: a property keeps its id when its slug changes.
    fn stored(&self) -> String {
        match self {
            Self::Property { id, .. } => id.to_string(),
            Self::Created | Self::Title => self.name(),
        }
    }

    fn kind(&self) -> PropertyKind {
        match self {
            Self::Created => PropertyKind::Date,
            Self::Title => PropertyKind::Text,
            Self::Property { kind, .. } => *kind,
        }
    }

    /// The direction it starts with: newest first, "Yes" first, and from A or 0 for the others.
    fn first_direction(&self) -> SortDirection {
        match self.kind() {
            PropertyKind::Date | PropertyKind::Boolean => SortDirection::Desc,
            PropertyKind::Text
            | PropertyKind::LongText
            | PropertyKind::Number
            | PropertyKind::Url
            | PropertyKind::Entity => SortDirection::Asc,
        }
    }

    /// What the database compares, on the row that a query reads. Each is `NULL` without a value.
    fn compared(&self) -> Vec<db::Raw> {
        let Self::Property { id, kind, .. } = self else {
            return match self {
                Self::Created => vec![db::raw!("created_at")],
                _ => vec![
                    db::raw!("title COLLATE ignore_case_accents"),
                    db::raw!("subtitle COLLATE ignore_case_accents"),
                ],
            };
        };
        let id = id.to_string();

        match kind {
            PropertyKind::Text | PropertyKind::LongText | PropertyKind::Url => {
                vec![db::raw!(r#"("values" ->> {id}::text) COLLATE ignore_case_accents"#)]
            }
            PropertyKind::Number => vec![db::raw!(
                r#"CASE jsonb_typeof("values" -> {id}::text)
                       WHEN 'number' THEN ("values" -> {id}::text)::numeric
                   END"#
            )],
            PropertyKind::Boolean => vec![db::raw!(
                r#"CASE jsonb_typeof("values" -> {id}::text)
                       WHEN 'boolean' THEN ("values" -> {id}::text)::boolean
                   END"#
            )],
            // The stored texts are in the order of their dates; a year comes before its months.
            PropertyKind::Date => vec![db::raw!(r#"("values" ->> {id}::text) COLLATE "C""#)],
            // The entity's own title, then its subtitle, to keep two namesakes apart.
            PropertyKind::Entity => ["title", "subtitle"]
                .map(|column| {
                    db::raw!(AssertSqlSafe(format!(
                        r#"(SELECT linked.{column}
                            FROM (SELECT "values" -> '{id}' -> 0 AS link) AS links
                            JOIN entities AS linked ON linked.id = COALESCE(link ->> 'entity', link #>> '{{}}')
                           ) COLLATE ignore_case_accents"#
                    )))
                })
                .into(),
        }
    }
}

/// How a list is sorted: what by, and in which direction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortOrder {
    by: SortBy,
    direction: SortDirection,
}

impl SortOrder {
    /// Items start with the last ones added.
    pub fn newest() -> Self {
        Self {
            by: SortBy::Created,
            direction: SortDirection::Desc,
        }
    }

    /// Entities start with their titles in alphabetical order.
    pub fn title() -> Self {
        Self {
            by: SortBy::Title,
            direction: SortDirection::Asc,
        }
    }

    /// The order named `sort`, as an address does, or `None` when a list with these `properties` isn't sorted by it.
    /// Without a valid direction, it's the one it starts with.
    pub fn named(sort: &str, direction: Option<SortDirection>, properties: &[impl TypeProperty]) -> Option<Self> {
        Self::find(direction, properties, |by| by.name() == sort)
    }

    /// The order that `stored` gave, or `None` when a list with these `properties` is no longer sorted by it.
    pub(super) fn remembered(stored: &str, direction: SortDirection, properties: &[impl TypeProperty]) -> Option<Self> {
        Self::find(Some(direction), properties, |by| by.stored() == stored)
    }

    fn find(
        direction: Option<SortDirection>,
        properties: &[impl TypeProperty],
        is_wanted: impl Fn(&SortBy) -> bool,
    ) -> Option<Self> {
        let by = choices(properties).into_iter().find(is_wanted)?;

        Some(Self {
            direction: direction.unwrap_or_else(|| by.first_direction()),
            by,
        })
    }

    pub(super) fn stored(&self) -> (String, SortDirection) {
        (self.by.stored(), self.direction)
    }

    /// The query string that asks for the same order, for the links to the other pages of the list.
    pub fn query(&self) -> [(&'static str, String); 2] {
        [
            ("sort", self.by.name()),
            ("direction", self.direction.name().to_owned()),
        ]
    }

    /// Sort the items or the entities that `query` reads. Those without a value come last in both directions, and those
    /// that are the same are in the order of their ids, so that no page repeats another.
    pub(super) fn sort<M>(&self, query: Builder<M>) -> Builder<M> {
        let directed = |expr: Expr| -> Order {
            match self.direction {
                SortDirection::Asc => expr.asc(),
                SortDirection::Desc => expr.desc(),
            }
        };
        // Every row has a date, and PostgreSQL already puts the missing values last from A to Z: without a comparison
        // that changes nothing, it can follow an index.
        let missing_first = self.direction == SortDirection::Desc && self.by != SortBy::Created;

        self.by
            .compared()
            .into_iter()
            .map(Expr::from)
            .fold(query, |query, compared| {
                query
                    .when(missing_first, |query| {
                        query.order_by(compared.clone().is_null().into_expr())
                    })
                    .order_by(directed(compared))
            })
            .order_by(directed(db::col("id")))
    }

    /// The page that has `id` in the list that `query` reads, in this order.
    pub(super) async fn page_of<M>(&self, id: Ulid, query: Builder<M>) -> laravel::Result<u64> {
        let sorted = db::sub(self.sort(query), "sorted");
        let ranked = db::table(sorted).select((db::col("id"), db::raw!("row_number() OVER ()").alias("position")));
        let position: Option<i64> = db::table(db::sub(ranked, "ranked"))
            .filter(db::col("id").eq(id))
            .value("position")
            .await?;

        Ok(position.map_or(1, |position| position.unsigned_abs().div_ceil(PER_PAGE)))
    }
}

/// What a list with these `properties` can be sorted by.
fn choices(properties: &[impl TypeProperty]) -> Vec<SortBy> {
    let sortable = properties
        .iter()
        .filter(|property| property.sortable())
        .map(|property| SortBy::Property {
            id: property.id(),
            slug: property.slug().to_owned(),
            label: property.label().to_owned(),
            kind: property.kind(),
        });

    [SortBy::Created, SortBy::Title].into_iter().chain(sortable).collect()
}

/// The order of a list and the others that its page offers.
pub struct ListOrder {
    pub order: SortOrder,
    choices: Vec<SortBy>,
}

impl ListOrder {
    /// The order that the address `sent`, or else the one the user chose last, or else the `default` one. An address
    /// that names an order the list doesn't have gets the `default` one too, so that a bookmark outlives a change of
    /// the type.
    pub fn of(sent: &SentOrder, chosen: SortOrder, default: SortOrder, properties: &[impl TypeProperty]) -> Self {
        let order = match &sent.sort {
            Some(sort) => {
                let direction = sent.direction.as_deref().and_then(SortDirection::parse);

                SortOrder::named(sort, direction, properties)
            }
            None => Some(chosen),
        };

        Self {
            order: order.unwrap_or(default),
            choices: choices(properties),
        }
    }
}

/// As the page receives it: the order as the address names it, and the choices, each with the direction it starts with.
/// The fixed ones have no label: the page names them.
impl Serialize for ListOrder {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut order = serializer.serialize_struct("ListOrder", 3)?;
        order.serialize_field("by", &self.order.by.name())?;
        order.serialize_field("direction", &self.order.direction)?;
        order.serialize_field("choices", &self.choices)?;
        order.end()
    }
}

impl Serialize for SortBy {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let label = match self {
            Self::Property { label, .. } => Some(label),
            Self::Created | Self::Title => None,
        };

        let mut by = serializer.serialize_struct("SortBy", 4)?;
        by.serialize_field("by", &self.name())?;
        by.serialize_field("label", &label)?;
        by.serialize_field("kind", &self.kind())?;
        by.serialize_field("direction", &self.first_direction())?;
        by.end()
    }
}
