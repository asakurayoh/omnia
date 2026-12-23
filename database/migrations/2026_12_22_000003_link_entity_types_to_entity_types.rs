use laravel::db::Transaction;

/// Properties that link entities to the entities of a type, as those of items do. An entity's `values` hold the ids of
/// its entities, which the index finds before one is deleted. Its card can show fields of them, beside its list of
/// properties: a layout stored as a list alone becomes the `list` of an object.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("entity_type_properties", |table| {
            // `entity_type_id` is the type that has the property. No cascade: a type that a property points to can't
            // be deleted.
            table
                .foreign_ulid("linked_entity_type_id")
                .nullable()
                .references("entity_types");
            table.boolean("multiple").default(false);
            table.jsonb("link_value").nullable();
        })
        .await?;

    tx.schema()
        .alter("entities", |table| {
            table.index("values").algorithm("gin");
        })
        .await?;

    tx.query(
        "UPDATE entity_types SET layout = jsonb_build_object('list', layout, 'fields', '{}'::jsonb) \
         WHERE jsonb_typeof(layout) = 'array'",
    )
    .update()
    .await?;

    Ok(())
}
