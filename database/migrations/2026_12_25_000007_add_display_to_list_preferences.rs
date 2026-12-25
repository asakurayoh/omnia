use laravel::db::Transaction;

/// Whether each user sees a list as cards or as a grid of images, beside the order they chose, which they may not have
/// chosen. See `docs/items.md#list-or-grid`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("list_preferences", |table| {
            table.string("sort").nullable().change();
            table.string("direction").length(4).nullable().change();
            table.string("display").length(4).default("list");
        })
        .await
}
