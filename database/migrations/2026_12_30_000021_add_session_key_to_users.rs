use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Every existing account gets a key of its own...
    tx.query("ALTER TABLE users ADD COLUMN session_key varchar(255) NOT NULL DEFAULT gen_random_uuid()::text")
        .statement()
        .await
        .map(drop)
}
