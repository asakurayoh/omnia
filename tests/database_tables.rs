use laravel::db;
use laravel::testing::prelude::*;

/// The tables that the whole installation shares, on purpose. Every other table must belong to spaces.
const SHARED_TABLES: [&str; 17] = [
    "cache",
    "cache_locks",
    "email_changes",
    "failed_jobs",
    "installations",
    "invitations",
    "job_batch_jobs",
    "job_batches",
    "jobs",
    "manager_requests",
    "memberships",
    "migrations",
    "sessions",
    "sign_in_requests",
    "spaces",
    "users",
    "visits",
];

#[laravel::test]
async fn every_table_belongs_to_spaces_or_is_declared_as_shared(_app: Application) -> laravel::Result<()> {
    let tables: Vec<(String, bool)> = tenancy::central(async {
        db::query!(
            "SELECT c.relname::text, c.relrowsecurity AND c.relforcerowsecurity AND ARRAY(
                 SELECT p.polname::text FROM pg_policy p WHERE p.polrelid = c.oid
             ) = ARRAY['tenancy']
             FROM pg_class c
             WHERE c.relkind IN ('r', 'p') AND c.relnamespace = 'public'::regnamespace
                 -- Laravel's own mark on the databases of tests.
                 AND c.relname <> 'refreshed_database'"
        )
        .select_as()
        .await
    })
    .await?;
    assert!(!tables.is_empty());

    for (name, protected) in tables {
        assert!(
            protected != SHARED_TABLES.contains(&name.as_str()),
            "`{name}` must either belong to spaces, with `tenancy::rows::belongs_to_tenant`, or be in SHARED_TABLES"
        );
    }

    Ok(())
}

#[laravel::test]
async fn references_between_the_tables_of_spaces_stay_in_the_space(_app: Application) -> laravel::Result<()> {
    let crossing: Vec<(String,)> = tenancy::central(async {
        db::query!(
            "SELECT c.conname::text
             FROM pg_constraint c
             JOIN pg_class child ON child.oid = c.conrelid AND child.relrowsecurity
             JOIN pg_class parent ON parent.oid = c.confrelid AND parent.relrowsecurity
             WHERE c.contype = 'f' AND NOT EXISTS (
                 SELECT FROM pg_attribute a
                 WHERE a.attrelid = c.conrelid AND a.attnum = ANY (c.conkey) AND a.attname = 'tenant_id'
             )"
        )
        .select_as()
        .await
    })
    .await?;

    assert!(
        crossing.is_empty(),
        "add {crossing:?} with `tenancy::rows::foreign` instead"
    );

    Ok(())
}
