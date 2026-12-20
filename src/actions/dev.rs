//! Shortcuts of the local dev toolbar, for testing the application quickly.

use laravel::{cache, db};

/// Empty every table but the migrations and the roles and permissions they create, and the cache. Truncating keeps the
/// schema under the running server intact; an edited migration still needs `migrate:fresh`.
pub async fn reset() -> laravel::Result<()> {
    db::query!(
        "DO $$
         DECLARE tables text;
         BEGIN
             SELECT string_agg(format('%I', tablename), ', ') INTO tables
             FROM pg_tables
             WHERE schemaname = current_schema()
                 AND tablename NOT IN ('migrations', 'roles', 'permissions', 'role_has_permissions');

             IF tables IS NOT NULL THEN
                 EXECUTE 'TRUNCATE TABLE ' || tables || ' RESTART IDENTITY CASCADE';
             END IF;
         END $$"
    )
    .unprepared()
    .await?;

    cache::flush().await
}
