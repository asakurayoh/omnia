use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("fields", |table| {
            table.text("help").nullable();
            table.integer("max_length").nullable();
            table.string("format").nullable();
            table.small_integer("decimals").nullable();
            // 15 digits before the point, and the 4 decimals that a field can have...
            table.decimal("minimum", 19, 4).nullable();
            table.decimal("maximum", 19, 4).nullable();
            table.boolean("several").nullable();
        })
        .await?;
    tx.query(
        "ALTER TABLE fields \
         ADD CONSTRAINT fields_address_check CHECK (address ~ '^[a-z0-9]([a-z0-9-]{0,38}[a-z0-9])?$'), \
         ADD CONSTRAINT fields_limits_check CHECK (minimum <= maximum)",
    )
    .statement()
    .await?;

    tenancy::rows::unique(tx, "fields", ["item_type_id", "address"]).await
}
