use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("item_types", |table| {
            table.ulid("id").primary();
            table.string("plural_name");
            table.string("singular_name");
            table.string("address");
            table.string("gender").nullable();
            table.string("icon");
            table.integer("position");
            table.timestamps();
        })
        .await?;
    tx.query(
        "ALTER TABLE item_types \
         ADD CONSTRAINT item_types_address_check CHECK (address ~ '^[a-z0-9][a-z0-9-]{0,38}[a-z0-9]$'), \
         ADD CONSTRAINT item_types_gender_check CHECK (gender IN ('masculine', 'feminine'))",
    )
    .statement()
    .await?;

    tenancy::rows::belongs_to_tenant(tx, "item_types").await?;
    tenancy::rows::unique(tx, "item_types", "address").await
}
