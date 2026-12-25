//! What the values of items and those of entities have in common in the database: both are keyed by the property of
//! their type, and link to entities the same way.

use std::collections::HashMap;

use laravel::db::{self, AssertSqlSafe, Json, col};
use laravel::str::Ulid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{DatePrecision, Image, ItemLink, Merge, PropertyValues, StoredTitles, TypeProperty, values};

/// The table of the items, or of the entities, and the columns that tell their type and what its properties link to.
/// The queries hold only these names and ids, so nothing a user wrote.
#[derive(Debug)]
pub struct Records {
    table: &'static str,
    type_key: &'static str,
    properties: &'static str,
    linked_type_key: &'static str,
    /// Whether they also have links to each other in `item_links`, which count as values.
    has_item_links: bool,
}

pub(super) static ITEMS: Records = Records {
    table: "items",
    type_key: "item_type_id",
    properties: "item_type_properties",
    linked_type_key: "entity_type_id",
    has_item_links: true,
};

pub(super) static ENTITIES: Records = Records {
    table: "entities",
    type_key: "entity_type_id",
    properties: "entity_type_properties",
    linked_type_key: "linked_entity_type_id",
    has_item_links: false,
};

/// An item or an entity with the titles it has now.
pub(super) struct Titled {
    pub id: Ulid,
    pub values: PropertyValues,
    pub titles: StoredTitles,
}

/// The JSON path, from a property's links, of the values associated with their entities.
const LINK_VALUES: &str = "$[*].value";

/// How many items, or entities, a merge reads and locks at once.
const BATCH: usize = 500;

/// How many items, or entities, use each property, by property id; only properties that some use are there.
#[derive(Debug, Default)]
pub struct PropertyUses {
    /// Those with a value for it.
    pub values: HashMap<Ulid, u64>,
    /// Those that link to several entities, or to several items, through it.
    pub several: HashMap<Ulid, u64>,
    /// Those that associate a value with one of its entities.
    pub link_values: HashMap<Ulid, u64>,
    /// Those with dates for it, or associated with its entities, by the precisions of these dates.
    pub dates: HashMap<Ulid, Vec<DateUses>>,
    /// The images of each gallery, not those that have some.
    pub images: HashMap<Ulid, u64>,
}

/// How many items, or entities, have dates of exactly these precisions for a property. One that associates a year with
/// an entity and a day with another has both, and counts once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DateUses {
    /// From the least precise to the most.
    pub precisions: Vec<DatePrecision>,
    pub count: u64,
}

impl DateUses {
    /// Whether one of the dates has another precision.
    pub(super) fn prevents(&self, precision: DatePrecision) -> bool {
        self.precisions.iter().any(|used| *used != precision)
    }
}

/// Whether the `value` of a property links to several entities. A gallery is a list too, whose images have an
/// extension.
fn has_several(value: &str) -> String {
    format!(
        "CASE jsonb_typeof({value})
             WHEN 'array' THEN jsonb_array_length({value}) > 1 AND {value} -> 0 -> 'extension' IS NULL
             ELSE FALSE
         END"
    )
}

impl Records {
    /// How many use each property, of every type. One query for all the counts but those of the dates, since it reads
    /// the whole table.
    pub async fn property_uses(&self) -> laravel::Result<PropertyUses> {
        let Self {
            table,
            type_key,
            properties,
            ..
        } = self;
        let value = r#"records."values" -> properties.id"#;
        let several = has_several(value);
        let rows = select(format!(
            r#"SELECT
                   properties.id AS key,
                   COUNT(*) AS "values",
                   COUNT(*) FILTER (WHERE {several}) AS several,
                   COUNT(*) FILTER (WHERE jsonb_path_exists({value}, '{LINK_VALUES}')) AS link_values,
                   COALESCE(SUM(CASE properties.kind WHEN 'gallery' THEN jsonb_array_length({value}) END), 0) AS images
               FROM {table} AS records
               JOIN {properties} AS properties ON properties.{type_key} = records.{type_key}
               WHERE records."values" ? properties.id
               GROUP BY properties.id"#
        ))
        .await?;

        let mut uses = PropertyUses::default();
        for row in rows {
            let property: Ulid = row.try_get("key")?;
            for (counts, column) in [
                (&mut uses.values, "values"),
                (&mut uses.several, "several"),
                (&mut uses.link_values, "link_values"),
                (&mut uses.images, "images"),
            ] {
                let count: i64 = row.try_get(column)?;
                if count > 0 {
                    counts.insert(property, count.unsigned_abs());
                }
            }
        }

        uses.dates = self.date_uses(None).await?;
        if self.has_item_links {
            let links = ItemLink::uses(None).await?;
            uses.values.extend(links.items);
            uses.several.extend(links.several);
        }

        Ok(uses)
    }

    /// The precisions of the dates of each property, by property id, of one type or of all; only properties with dates
    /// are there.
    pub async fn date_uses(&self, of_type: Option<Ulid>) -> laravel::Result<HashMap<Ulid, Vec<DateUses>>> {
        let Self {
            table,
            type_key,
            properties,
            ..
        } = self;
        let of_type = of_type.map_or("TRUE".to_owned(), |id| format!("records.{type_key} = '{id}'"));
        // Each precision has its own length.
        let has_length = |length: u8| format!("bool_or(length(dates.date) = {length})");
        let (year, month, day) = (has_length(4), has_length(7), has_length(10));
        let rows = select(format!(
            r#"SELECT key, "year", "month", "day", COUNT(*) AS count
               FROM (
                   SELECT properties.id AS key, {year} AS "year", {month} AS "month", {day} AS "day"
                   FROM {table} AS records
                   JOIN {properties} AS properties ON properties.{type_key} = records.{type_key}
                   CROSS JOIN LATERAL (
                       SELECT records."values" ->> properties.id AS date
                       WHERE properties.kind = 'date'
                       UNION ALL
                       SELECT value #>> '{{}}'
                       FROM jsonb_path_query(records."values" -> properties.id, '{LINK_VALUES}') AS value
                       WHERE properties.link_value ->> 'kind' = 'date'
                   ) AS dates
                   WHERE {of_type} AND records."values" ? properties.id
                   GROUP BY properties.id, records.id
               ) AS records
               GROUP BY key, "year", "month", "day"
               ORDER BY key, "year" DESC, "month" DESC, "day""#
        ))
        .await?;

        let mut uses: HashMap<Ulid, Vec<DateUses>> = HashMap::new();
        for row in rows {
            let mut precisions = Vec::new();
            for (precision, column) in [
                (DatePrecision::Year, "year"),
                (DatePrecision::Month, "month"),
                (DatePrecision::Day, "day"),
            ] {
                if row.try_get(column)? {
                    precisions.push(precision);
                }
            }
            let count: i64 = row.try_get("count")?;
            uses.entry(row.try_get("key")?).or_default().push(DateUses {
                precisions,
                count: count.unsigned_abs(),
            });
        }

        Ok(uses)
    }

    /// How many of the type have a value for each property, by property id; only properties with values are there.
    pub async fn counts_by_property(&self, of_type: Ulid) -> laravel::Result<HashMap<Ulid, u64>> {
        let mut counts = self.counts("TRUE", of_type).await?;
        if self.has_item_links {
            counts.extend(ItemLink::uses(Some(of_type)).await?.items);
        }

        Ok(counts)
    }

    /// The types of the items that they link to, as [`ItemLink::linked_types`] gives them.
    pub(super) async fn linked_types(&self) -> laravel::Result<HashMap<Ulid, HashMap<Ulid, u64>>> {
        if self.has_item_links {
            ItemLink::linked_types().await
        } else {
            Ok(HashMap::new())
        }
    }

    /// How many link to several entities or items through each property, the same way.
    pub async fn counts_with_several(&self, of_type: Ulid) -> laravel::Result<HashMap<Ulid, u64>> {
        let mut counts = self.counts(&has_several("value"), of_type).await?;
        if self.has_item_links {
            counts.extend(ItemLink::uses(Some(of_type)).await?.several);
        }

        Ok(counts)
    }

    /// How many of the type have, for each property, a `value` for which `condition` holds.
    async fn counts(&self, condition: &str, of_type: Ulid) -> laravel::Result<HashMap<Ulid, u64>> {
        let Self { table, type_key, .. } = self;
        let rows = select(format!(
            r#"SELECT key, COUNT(*) AS count
               FROM {table} CROSS JOIN LATERAL jsonb_each({table}."values") AS entry (key, value)
               WHERE {type_key} = '{of_type}' AND {condition}
               GROUP BY key"#
        ))
        .await?;

        values::counts(rows)
    }

    /// Whether one associates a value with an entity of `property`, as `PropertyUses::link_values` counts.
    pub fn has_link_values(&self, property: Ulid) -> db::Raw {
        let table = self.table;

        db::raw!(AssertSqlSafe(format!(
            r#"jsonb_path_exists({table}."values" -> '{property}', '{LINK_VALUES}')"#
        )))
    }

    /// Delete the values associated with the entities of `property`, of the type `owner`: each entity stays, once, at
    /// the place of its first row. The activity log has their number, in the entry of the property, not an entry for
    /// each.
    pub async fn delete_link_values(&self, owner: Ulid, property: Ulid) -> laravel::Result<()> {
        let Self { table, type_key, .. } = self;
        statement(format!(
            r#"UPDATE {table}
               SET "values" = jsonb_set("values", ARRAY['{property}'], (
                   SELECT jsonb_agg(entity ORDER BY position)
                   FROM (
                       SELECT COALESCE(link -> 'entity', link) AS entity, MIN(position) AS position
                       FROM jsonb_array_elements("values" -> '{property}')
                           WITH ORDINALITY AS links (link, position)
                       GROUP BY 1
                   ) AS entities
               ))
               WHERE {type_key} = '{owner}' AND jsonb_typeof("values" -> '{property}') = 'array'"#
        ))
        .await
    }

    /// Whether one has a value for `property`.
    pub fn has_value(&self, property: Ulid) -> db::Raw {
        let table = self.table;

        db::raw!(AssertSqlSafe(format!(
            r#"jsonb_exists({table}."values", '{property}')"#
        )))
    }

    /// The images of the galleries of those of the type, or of its gallery `property` alone.
    pub async fn gallery_images(&self, of_type: Ulid, property: Option<Ulid>) -> laravel::Result<Vec<Image>> {
        let Self { table, type_key, .. } = self;
        let galleries = property.map_or("$.*".to_owned(), |id| format!("$.\"{id}\""));
        let rows = select(format!(
            r#"SELECT jsonb_path_query("values", '{galleries}[*] ? (exists(@.extension))') AS image
               FROM {table}
               WHERE {type_key} = '{of_type}'"#
        ))
        .await?;

        rows.iter().map(|row| row.try_get("image")).collect()
    }

    /// Whether one has a gallery with an image.
    pub(super) fn has_gallery(&self) -> db::Raw {
        let table = self.table;

        db::raw!(AssertSqlSafe(format!(
            r#"jsonb_path_exists({table}."values", '$.*[*].extension')"#
        )))
    }

    /// Delete the values that those of the type `owner` have for `property`. The activity log has their number, in the
    /// entry of the property, not an entry for each.
    pub async fn delete_values(&self, owner: Ulid, property: Ulid) -> laravel::Result<()> {
        let Self { table, type_key, .. } = self;
        statement(format!(
            r#"UPDATE {table}
               SET "values" = "values" - '{property}'
               WHERE {type_key} = '{owner}' AND jsonb_exists("values", '{property}')"#
        ))
        .await
    }

    /// Those that name `entity`: linked through a property, or associated with another entity as its value. The shapes
    /// that the entity's id can have in the values are an array, not a join, so that PostgreSQL uses the index of
    /// `values`.
    pub fn naming(&self, entity: Ulid) -> db::Raw {
        self.naming_any(&[entity])
    }

    /// The same for one of `entities`.
    fn naming_any(&self, entities: &[Ulid]) -> db::Raw {
        let table = self.table;
        let shapes = self.shapes(entities);

        db::raw!(AssertSqlSafe(format!(
            r#"{table}."values" @> ANY (ARRAY(SELECT shape FROM ({shapes}) AS shapes))"#
        )))
    }

    /// Make every link to the entity that `merge` deletes lead to the one it keeps, and return how many now name that one
    /// instead. `properties` are those of every type. The rows are locked by id. Their `updated_at` stays: it
    /// isn't an edit of them.
    pub async fn merge(&self, merge: Merge, properties: &[impl TypeProperty + Sync]) -> laravel::Result<u64> {
        let table = self.table;
        let mut changed = 0;
        let mut after = String::new();
        loop {
            let rows = db::table(table)
                .select(["id", "values"])
                .filter(self.naming(merge.deleted))
                .filter(col("id").ne(merge.deleted))
                .filter(col("id").gt(&after))
                .order_by("id")
                .limit(BATCH as u64)
                .lock_for_update()
                .get::<(Ulid, Json<PropertyValues>)>()
                .await?;
            let Some((last, _)) = rows.last() else {
                return Ok(changed);
            };
            after = last.to_string();

            for (id, mut values) in rows {
                merge.apply(id, properties, &mut values);
                db::table(table)
                    .filter(col("id").eq(id))
                    .update(db::values! { values: values })
                    .await?;
                // The entity kept only loses its links to the other one.
                changed += u64::from(id != merge.kept);
            }
        }
    }

    /// The ids of those of the type, only the ones that name one of `entities` when they are given.
    pub(super) async fn ids_of(&self, of_type: Ulid, entities: Option<&[Ulid]>) -> laravel::Result<Vec<Ulid>> {
        db::table(self.table)
            .filter(col(self.type_key).eq(of_type))
            .filter(entities.map(|entities| self.naming_any(entities)))
            .order_by("id")
            .pluck("id")
            .await
    }

    pub(super) async fn titled(&self, ids: &[Ulid]) -> laravel::Result<Vec<Titled>> {
        let rows = db::table(self.table)
            .select(["id", "values", "title", "sort_title"])
            .filter(col("id").is_in(ids))
            .get::<(Ulid, Json<PropertyValues>, Option<String>, Option<String>)>()
            .await?;

        Ok(rows
            .into_iter()
            .map(|(id, Json(values), title, sort_title)| Titled {
                id,
                values,
                titles: StoredTitles { title, sort_title },
            })
            .collect())
    }

    /// Give each its titles. Their `updated_at` stays: it isn't an edit of them.
    pub(super) async fn save_titles(&self, titles: &[(Ulid, StoredTitles)]) -> laravel::Result<()> {
        if titles.is_empty() {
            return Ok(());
        }

        let rows: Vec<Value> = titles
            .iter()
            .map(|(id, StoredTitles { title, sort_title })| json!({ "id": id, "title": title, "sort_title": sort_title }))
            .collect();
        db::default_connection()?
            .query(AssertSqlSafe(format!(
                "UPDATE {table}
                 SET title = titles.title, sort_title = titles.sort_title
                 FROM jsonb_to_recordset($1::text::jsonb) AS titles (id text, title text, sort_title text)
                 WHERE {table}.id = titles.id",
                table = self.table,
            )))
            .bind(json!(rows).to_string())
            .update()
            .await?;

        Ok(())
    }

    /// The query of each `shape` that the id of each `entity` can have in the values.
    fn shapes(&self, entities: &[Ulid]) -> String {
        let Self {
            properties,
            linked_type_key,
            ..
        } = self;
        let ids: Vec<String> = entities.iter().map(|id| format!("'{id}'")).collect();

        format!(
            r#"SELECT linked.id AS entity, jsonb_build_object(properties.id, jsonb_build_array(link.shape)) AS shape
               FROM entities AS linked
               CROSS JOIN {properties} AS properties
               CROSS JOIN LATERAL (VALUES
                   (properties.{linked_type_key}::text, to_jsonb(linked.id)),
                   (properties.{linked_type_key}::text, jsonb_build_object('entity', linked.id)),
                   (properties.link_value ->> 'entity_type_id', jsonb_build_object('value', linked.id))
               ) AS link (entity_type_id, shape)
               WHERE linked.id IN ({ids}) AND link.entity_type_id = linked.entity_type_id"#,
            ids = ids.join(", "),
        )
    }

    /// How many of each type name each of `entities`, by entity id then by type id; of one user's when `owner` is given,
    /// as only items have one. An entity that only names itself isn't there. Each shape is one search of the index of
    /// `values`; one that names an entity in several shapes counts once.
    pub async fn counts_by_entity(
        &self,
        entities: &[Ulid],
        owner: Option<u64>,
    ) -> laravel::Result<HashMap<Ulid, HashMap<Ulid, u64>>> {
        if entities.is_empty() {
            return Ok(HashMap::new());
        }

        let Self { table, type_key, .. } = self;
        let of_owner = owner.map_or("TRUE".to_owned(), |id| format!("records.user_id = {id}"));
        let shapes = self.shapes(entities);
        let rows = select(format!(
            r#"WITH shapes AS MATERIALIZED ({shapes})
               SELECT shapes.entity, records.{type_key} AS type, COUNT(DISTINCT records.id) AS count
               FROM shapes
               JOIN {table} AS records ON records."values" @> shapes.shape
               WHERE {of_owner} AND records.id <> shapes.entity
               GROUP BY shapes.entity, records.{type_key}"#
        ))
        .await?;

        let mut counts: HashMap<Ulid, HashMap<Ulid, u64>> = HashMap::new();
        for row in rows {
            let count: i64 = row.try_get("count")?;
            counts
                .entry(row.try_get("entity")?)
                .or_default()
                .insert(row.try_get("type")?, count.unsigned_abs());
        }

        Ok(counts)
    }
}

async fn select(sql: String) -> laravel::Result<Vec<db::Row>> {
    db::default_connection()?.query(AssertSqlSafe(sql)).select().await
}

async fn statement(sql: String) -> laravel::Result<()> {
    db::default_connection()?.query(AssertSqlSafe(sql)).update().await?;

    Ok(())
}
