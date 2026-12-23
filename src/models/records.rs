//! What the values of items and those of entities have in common in the database: both are keyed by the property of
//! their type, and link to entities the same way.

use std::collections::HashMap;

use laravel::db::{self, AssertSqlSafe};
use laravel::str::Ulid;

use crate::models::values;

/// The table of the items, or of the entities, and the columns that tell their type and what its properties link to.
/// The queries hold only these names and ids, so nothing a user wrote.
#[derive(Debug)]
pub struct Records {
    table: &'static str,
    type_key: &'static str,
    properties: &'static str,
    linked_type_key: &'static str,
}

pub(super) static ITEMS: Records = Records {
    table: "items",
    type_key: "item_type_id",
    properties: "item_type_properties",
    linked_type_key: "entity_type_id",
};

pub(super) static ENTITIES: Records = Records {
    table: "entities",
    type_key: "entity_type_id",
    properties: "entity_type_properties",
    linked_type_key: "linked_entity_type_id",
};

/// The JSON path, from a property's links, of the values associated with their entities.
const LINK_VALUES: &str = "$[*].value";

impl Records {
    /// How many have a value for each property, by property id; only properties with values are there. Of one type's
    /// properties when `of_type` is given.
    pub async fn counts_by_property(&self, of_type: Option<Ulid>) -> laravel::Result<HashMap<Ulid, u64>> {
        self.counts("TRUE", of_type).await
    }

    /// How many link to several entities through each property, the same way.
    pub async fn counts_with_several(&self, of_type: Option<Ulid>) -> laravel::Result<HashMap<Ulid, u64>> {
        self.counts(
            "CASE jsonb_typeof(value) WHEN 'array' THEN jsonb_array_length(value) > 1 ELSE FALSE END",
            of_type,
        )
        .await
    }

    /// How many associate a value with an entity of each property, the same way.
    pub async fn counts_with_link_values(&self) -> laravel::Result<HashMap<Ulid, u64>> {
        self.counts(&format!("jsonb_path_exists(value, '{LINK_VALUES}')"), None)
            .await
    }

    /// How many have, for each property, a `value` for which `condition` holds.
    async fn counts(&self, condition: &str, of_type: Option<Ulid>) -> laravel::Result<HashMap<Ulid, u64>> {
        let Self { table, type_key, .. } = self;
        let of_type = of_type.map_or("TRUE".to_owned(), |id| format!("{type_key} = '{id}'"));
        let rows = select(format!(
            r#"SELECT key, COUNT(*) AS count
               FROM {table} CROSS JOIN LATERAL jsonb_each({table}."values") AS entry (key, value)
               WHERE {of_type} AND {condition}
               GROUP BY key"#
        ))
        .await?;

        values::counts(rows)
    }

    /// Whether one associates a value with an entity of `property`, as `counts_with_link_values` counts.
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

    /// How many of each type name each of `entities`, by entity id then by type id: linked through a property, or
    /// associated with another entity as its value. An entity that only names itself isn't there.
    pub async fn counts_by_entity(&self, entities: &[Ulid]) -> laravel::Result<HashMap<Ulid, HashMap<Ulid, u64>>> {
        if entities.is_empty() {
            return Ok(HashMap::new());
        }

        let Self {
            table,
            type_key,
            properties,
            linked_type_key,
        } = self;
        let ids: Vec<String> = entities.iter().map(|id| format!("'{id}'")).collect();
        let rows = select(format!(
            r#"SELECT linked.id AS entity, records.{type_key} AS type, COUNT(DISTINCT records.id) AS count
               FROM entities AS linked
               CROSS JOIN {properties} AS properties
               CROSS JOIN LATERAL (VALUES
                   (properties.{linked_type_key}::text, to_jsonb(linked.id)),
                   (properties.{linked_type_key}::text, jsonb_build_object('entity', linked.id)),
                   (properties.link_value ->> 'entity_type_id', jsonb_build_object('value', linked.id))
               ) AS link (entity_type_id, shape)
               JOIN {table} AS records ON records.{type_key} = properties.{type_key}
                   AND records."values" @> jsonb_build_object(properties.id, jsonb_build_array(link.shape))
               WHERE linked.id IN ({ids}) AND link.entity_type_id = linked.entity_type_id AND records.id <> linked.id
               GROUP BY 1, 2"#,
            ids = ids.join(", "),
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
