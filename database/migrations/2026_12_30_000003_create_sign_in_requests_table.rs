use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sign_in_requests", |table| {
            table.ulid("id").primary();
            table.string("email");
            table.string("network");
            table.boolean("remember");
            table.string("code_hash").nullable();
            table.small_integer("tries").default(0);
            table.boolean("rescued").default(false);
            table.timestamp("expires_at");
            table.timestamp("closed_at").nullable();
            table.timestamp("created_at").index();
            table.index(["email", "created_at"]);
            table.index(["network", "created_at"]);
        })
        .await
}
