//! These tests commit what they write, each to a database of its own: see `create_committing`.

use app::actions::memberships;
use app::models::{JournalEntry, Role, Space, User};
use app::spaces;
use app::support::locale::Locale;
use app::testing::{create_committing, install, rebuild_database};
use laravel::db;
use laravel::model::create;
use laravel::queue::{Queueable, job};
use tenancy::queue::TenantAware;
use tenancy::testing::prelude::*;

#[laravel::test]
async fn a_space_cannot_reach_the_rows_of_another_with_a_model() -> laravel::Result<()> {
    let app = create_committing("test_isolation_model");

    app.scope(async || {
        let (family, club) = two_spaces(&app).await?;
        let entry = family.run(async { record("invited").await }).await?;

        club.run(async {
            record("closed").await?;
            assert_eq!(actions().await?, ["closed"]);
            assert!(JournalEntry::find(entry.id).await?.is_none());

            let theirs = || JournalEntry::query().filter(JournalEntry::id.eq(entry.id));
            assert_eq!(theirs().update().action("changed").await?, 0);
            assert_eq!(theirs().delete().await?, 0);

            Ok::<_, laravel::Error>(())
        })
        .await?;

        assert_eq!(family.run(async { actions().await }).await?, ["invited"]);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_space_cannot_reach_the_rows_of_another_with_raw_sql() -> laravel::Result<()> {
    let app = create_committing("test_isolation_sql");

    app.scope(async || {
        let (family, club) = two_spaces(&app).await?;
        let id = family.run(async { record("invited").await }).await?.id;

        club.run(async {
            let seen = db::query!("SELECT id FROM journal_entries WHERE id = {id}")
                .select()
                .await?;
            assert!(seen.is_empty());

            let changed = db::query!("UPDATE journal_entries SET action = 'changed' WHERE id = {id}")
                .update()
                .await?;
            assert_eq!(changed, 0);

            let deleted = db::query!("DELETE FROM journal_entries").delete().await?;
            assert_eq!(deleted, 0);

            Ok::<_, laravel::Error>(())
        })
        .await?;

        assert_eq!(family.run(async { actions().await }).await?, ["invited"]);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_tables_of_spaces_look_empty_outside_a_space() -> laravel::Result<()> {
    let app = create_committing("test_isolation_outside");

    app.scope(async || {
        let (family, _) = two_spaces(&app).await?;
        family.run(async { record("invited").await }).await?;

        tenancy::central(async {
            assert!(actions().await?.is_empty());
            assert!(record("invited").await.is_err());

            Ok::<_, laravel::Error>(())
        })
        .await?;

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_database_refuses_a_reference_to_a_row_of_another_space() -> laravel::Result<()> {
    let app = create_committing("test_isolation_reference");

    app.scope(async || {
        let (family, club) = two_spaces(&app).await?;
        let id = family.run(async { record("invited").await }).await?.id;
        tenancy::central(async { add_notes_table().await }).await?;

        let refused = club
            .run(async {
                db::query!("INSERT INTO notes (journal_entry_id) VALUES ({id})")
                    .insert()
                    .await
            })
            .await;
        assert!(
            refused
                .unwrap_err()
                .to_string()
                .contains("notes_journal_entry_id_foreign")
        );

        family
            .run(async {
                db::query!("INSERT INTO notes (journal_entry_id) VALUES ({id})")
                    .insert()
                    .await
            })
            .await?;

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_queued_job_runs_in_the_space_that_dispatched_it() -> laravel::Result<()> {
    let app = app::testing::configure_committing("test_isolation_queue")
        .with_env("QUEUE_CONNECTION", "database")
        .create();

    app.scope(async || {
        let (family, club) = two_spaces(&app).await?;

        family.run(async { RecordInJournal.dispatch().await.map(drop) }).await?;
        assert!(family.run(async { actions().await }).await?.is_empty());
        app.command("queue:work --stop-when-empty").await.assert_successful();

        assert_eq!(family.run(async { actions().await }).await?, ["ran a job"]);
        assert!(club.run(async { actions().await }).await?.is_empty());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_role_that_bypasses_row_level_security_is_refused() -> laravel::Result<()> {
    let admin = std::env::var("DATABASE_ADMIN_URL").expect("DATABASE_ADMIN_URL is set, as in DDEV and CI");
    let app = app::testing::configure_committing("test_isolation_role")
        .with_env("DATABASE_URL", admin)
        .create();

    app.scope(async || {
        let (family, _) = two_spaces(&app).await?;
        let ann = User::factory().create().await?;
        memberships::add(&ann, &family, Role::Reader).await?;

        let refused = family.try_run(async { actions().await }).await;
        assert!(refused.unwrap_err().to_string().contains("row-level security"));
        app.get(format!("/{}", family.address))
            .acting_as(&ann)
            .await
            .assert_status(500);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn files_and_cache_keys_never_collide(_app: Application) -> laravel::Result<()> {
    let (family, club) = (Space::factory().create().await?, Space::factory().create().await?);
    let names = async || (spaces::file_path("logo.png"), spaces::cache_key("report"));

    let (family_file, family_key) = family.run(async { names().await }).await;
    let (club_file, club_key) = club.run(async { names().await }).await;

    assert_ne!(family_file, club_file);
    assert_ne!(family_key, club_key);
    assert!(family_file.contains(&family.id.to_string()) && family_file.ends_with("/logo.png"));
    assert!(family_key.contains(&family.id.to_string()) && family_key.ends_with(":report"));

    Ok(())
}

#[laravel::test]
#[should_panic(expected = "no space is open")]
async fn a_file_path_needs_an_open_space(_app: Application) {
    spaces::file_path("logo.png");
}

#[laravel::test]
#[should_panic(expected = "no space is open")]
async fn a_cache_key_needs_an_open_space(_app: Application) {
    spaces::cache_key("report");
}

#[derive(Queueable)]
struct RecordInJournal;

#[job]
impl RecordInJournal {
    fn middleware(&self) -> TenantAware {
        TenantAware
    }

    async fn handle(self) -> laravel::Result<()> {
        record("ran a job").await.map(drop)
    }
}

async fn two_spaces(app: &Application) -> laravel::Result<(Space, Space)> {
    rebuild_database(app).await;
    install(Locale::En).await?;

    Ok((Space::factory().create().await?, Space::factory().create().await?))
}

async fn record(action: &str) -> laravel::Result<JournalEntry> {
    create!(JournalEntry { action: action }).await
}

async fn actions() -> laravel::Result<Vec<String>> {
    let entries = JournalEntry::query().order_by(JournalEntry::position).get().await?;

    Ok(entries.into_iter().map(|entry| entry.action).collect())
}

/// A second table that belongs to spaces, whose rows refer to the journal's.
async fn add_notes_table() -> laravel::Result<()> {
    db::transaction(async |tx| {
        tx.schema()
            .create("notes", |table| {
                table.id();
                table.foreign_ulid("journal_entry_id");
            })
            .await?;
        tenancy::rows::belongs_to_tenant(tx, "notes").await?;
        tenancy::rows::foreign(tx, "notes", "journal_entry_id")
            .on("journal_entries")
            .await
    })
    .await
}
