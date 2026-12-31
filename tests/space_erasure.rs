//! These tests commit what they write, each to a database of its own: see `create_committing`.

use std::collections::BTreeMap;

use app::actions::item_types::{self, Choices, fields, shared_fields};
use app::actions::memberships::{self, invitations};
use app::actions::space_deletion;
use app::jobs::of_space;
use app::models::{FieldKind, JournalEntry, ManagerChange, ManagerRequest, Role, Settings, Space, User, Visit};
use app::spaces;
use app::support::locale::Locale;
use app::testing::{configure_committing, install, rebuild_database};
use laravel::cache;
use laravel::config::database::ConnectionConfig;
use laravel::db::{self, AssertSqlSafe};
use laravel::foundation::ApplicationBuilder;
use laravel::model::create;
use laravel::queue::{self, IntoMiddleware, Queueable, job};
use laravel::storage::{self, FakeDisk};
use laravel::stream::TryStreamExt;
use laravel::time::Timestamp;
use tenancy::testing::prelude::*;

/// Every shared table where the test leaves something about a space, besides those that refer to `spaces`.
const SHARED_TABLES: [&str; 5] = ["cache", "cache_locks", "failed_jobs", "job_batches", "jobs"];

fn app_with(database: &'static str) -> Application {
    configure(database).create()
}

fn configure(database: &'static str) -> ApplicationBuilder {
    configure_committing(database)
        .with_envs([("QUEUE_CONNECTION", "database"), ("CACHE_STORE", "database")])
        .with_config(move |config, _| {
            // Row-level security hides the rows of the spaces from the application's own role...
            let url = std::env::var("DATABASE_ADMIN_URL").expect("DATABASE_ADMIN_URL is set, as in DDEV and CI");
            let (server, _) = url.rsplit_once('/').expect("DATABASE_ADMIN_URL names a database");
            let connection = ConnectionConfig::new(format!("{server}/{database}"));
            config.database.add_connection("admin", connection);
        })
}

/// Put something of the space in every table that belongs to spaces, and everywhere else that a space writes.
///
/// A new table of spaces needs a row here: `nothing_of_an_erased_space_remains` fails without it.
async fn fill(space: &Space, user: &User) -> laravel::Result<()> {
    memberships::add(user, space, Role::Manager).await?;
    invitations::prepare_first_manager(user, space, "lou@example.com").await?;
    create!(ManagerRequest {
        space_id: space.id,
        user_id: user.id,
        asker_id: user.id,
        change: ManagerChange::Removal,
        expires_at: laravel::now().timestamp()
    })
    .await?;
    // Not the same one for two spaces: a superadmin visits one at a time...
    create!(Visit {
        user_id: User::factory().superadmin().create().await?.id,
        space_id: space.id,
        expires_at: laravel::now().timestamp()
    })
    .await?;

    // With its field and the place of that field...
    item_types::create(user, space, books()).await?.unwrap();
    // One that no type uses, so that nothing else takes it away...
    shared_fields::create(user, space, FieldKind::Text, location()).await?;

    space
        .run(async {
            JournalEntry::factory().create().await?;

            for disk in ["local", "public"] {
                storage::disk(disk)?
                    .put(&spaces::file_path("photos/ann.jpg"), "photo")
                    .await?;
            }
            cache::put(&spaces::cache_key("report"), &"report", 90.days()).await?;
            assert!(cache::lock(&spaces::cache_key("import"), 90.days())?.acquire().await?);
            queue::batch([RecordInJournal])
                .name(spaces::cache_key("import"))
                .await?;
            Fail.dispatch().await.map(drop)
        })
        .await
}

fn books() -> Choices {
    Choices {
        plural_name: "Books".to_owned(),
        singular_name: "Book".to_owned(),
        address: "books".to_owned(),
        gender: None,
        icon: "book".to_owned(),
    }
}

fn location() -> fields::Choices {
    fields::Choices {
        name: "Location".to_owned(),
        address: "location".to_owned(),
        help: None,
        settings: Settings::default(),
    }
}

/// How many rows of each table name the space.
async fn traces(space: &Space) -> laravel::Result<BTreeMap<String, i64>> {
    let id = space.id.to_string();
    let admin = db::connection("admin")?;
    let tables: Vec<(String,)> = admin
        .query("SELECT tablename::text FROM pg_tables WHERE schemaname = 'public'")
        .select_as()
        .await?;

    let mut traces = BTreeMap::new();
    for (table,) in tables {
        let count = admin
            .query(AssertSqlSafe(format!(
                "SELECT count(*) FROM \"{table}\" AS t WHERE strpos(t::text, '{id}') > 0"
            )))
            .scalar::<i64>()
            .await?;
        traces.insert(table, count.unwrap_or_default());
    }

    Ok(traces)
}

/// The tables that belong to spaces, and those that refer to one.
async fn tables_of_spaces() -> laravel::Result<Vec<String>> {
    let tables: Vec<(String,)> = db::connection("admin")?
        .query(
            "SELECT relname::text FROM pg_class
             WHERE relnamespace = 'public'::regnamespace AND relkind IN ('r', 'p') AND relrowsecurity
             UNION SELECT conrelid::regclass::text FROM pg_constraint
             WHERE contype = 'f' AND confrelid = 'spaces'::regclass",
        )
        .select_as()
        .await?;

    Ok(tables.into_iter().map(|(table,)| table).collect())
}

async fn paths(disk: &FakeDisk, space: &Space) -> laravel::Result<Vec<String>> {
    let mut paths: Vec<String> = disk.all_files("").try_collect().await?;
    paths.extend(disk.all_directories("").try_collect::<Vec<String>>().await?);
    let id = space.id.to_string();
    paths.retain(|path| path.contains(&id));

    Ok(paths)
}

#[laravel::test]
async fn nothing_of_an_erased_space_remains() -> laravel::Result<()> {
    let app = app_with("test_erasure_everything");

    app.scope(async || {
        rebuild_database(&app).await;
        let disks = [storage::fake("local")?, storage::fake("public")?];
        install(Locale::En).await?;
        let ann = User::factory().create().await?;
        let family = Space::factory().create().await?;
        let club = Space::factory().create().await?;
        for space in [&family, &club] {
            fill(space, &ann).await?;
        }
        app.command("queue:work --stop-when-empty").await.assert_successful();
        for space in [&family, &club] {
            space.run(async { RecordInJournal.dispatch().await.map(drop) }).await?;
        }
        delete(&family).await?;

        let before = traces(&family).await?;
        for table in tables_of_spaces()
            .await?
            .iter()
            .map(String::as_str)
            .chain(SHARED_TABLES)
        {
            assert!(before[table] > 0, "put something of the space in `{table}`, in `fill`");
        }
        let others = traces(&club).await?;
        for disk in &disks {
            assert!(!paths(disk, &family).await?.is_empty());
        }

        app.travel(30.days());
        app.command("spaces:erase").await.assert_successful();

        let after: BTreeMap<_, _> = traces(&family)
            .await?
            .into_iter()
            .filter(|(_, rows)| *rows > 0)
            .collect();
        assert!(after.is_empty(), "rows remain in {after:?}");
        assert_eq!(traces(&club).await?, others);
        for disk in &disks {
            assert!(paths(disk, &family).await?.is_empty());
            assert!(!paths(disk, &club).await?.is_empty());
        }
        assert!(User::find(ann.id).await?.is_some());

        // Run again, it finds nothing to do...
        app.command("spaces:erase").await.assert_successful();
        assert_eq!(traces(&club).await?, others);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_space_is_kept_until_its_date() -> laravel::Result<()> {
    let app = app_with("test_erasure_date");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let (family, club) = (Space::factory().create().await?, Space::factory().create().await?);
        delete(&family).await?;

        app.travel(29.days());
        app.command("spaces:erase").await.assert_successful();
        assert_eq!(Space::query().count().await?, 2);

        app.travel(1.days());
        app.command("spaces:erase").await.assert_successful();
        assert!(Space::find(family.id).await?.is_none() && Space::find(club.id).await?.is_some());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_failure_stops_neither_the_others_nor_the_next_run() -> laravel::Result<()> {
    let app = app_with("test_erasure_failure");

    app.scope(async || {
        rebuild_database(&app).await;
        let disks = [storage::fake("local")?, storage::fake("public")?];
        let ann = install(Locale::En).await?;
        let family = Space::factory().create().await?;
        let club = Space::factory().create().await?;
        for space in [&family, &club] {
            fill(space, &ann).await?;
            delete(space).await?;
        }
        app.travel(30.days());

        // The space itself goes last, so its data is already gone when this fails...
        let admin = db::connection("admin")?;
        admin
            .query("CREATE FUNCTION refuse() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE 'refused'; END $$")
            .statement()
            .await?;
        admin
            .query(AssertSqlSafe(format!(
                "CREATE TRIGGER refuse BEFORE DELETE ON spaces FOR EACH ROW
                 WHEN (OLD.id = '{}') EXECUTE FUNCTION refuse()",
                family.id
            )))
            .statement()
            .await?;
        app.command("spaces:erase").await.assert_exit_code(1);
        assert!(Space::find(family.id).await?.is_some() && Space::find(club.id).await?.is_none());

        admin.query("DROP TRIGGER refuse ON spaces").statement().await?;
        app.command("spaces:erase").await.assert_successful();
        assert!(traces(&family).await?.values().all(|rows| *rows == 0));
        assert!(paths(&disks[0], &family).await?.is_empty());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_space_that_cannot_be_opened_does_not_stop_the_erasure() -> laravel::Result<()> {
    // The application refuses to open a space with a role that sees every row...
    let admin = std::env::var("DATABASE_ADMIN_URL").expect("DATABASE_ADMIN_URL is set, as in DDEV and CI");
    let app = configure("test_erasure_unopened")
        .with_env("DATABASE_URL", admin)
        .create();

    app.scope(async || {
        rebuild_database(&app).await;
        for _ in 0..2 {
            Space::factory().being_deleted().create().await?;
        }
        app.travel(30.days());

        app.command("spaces:erase")
            .await
            .assert_exit_code(1)
            .assert_error_output_contains("Spaces that failed: 2.");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_space_restored_at_the_last_moment_is_kept() -> laravel::Result<()> {
    let app = app_with("test_erasure_restored");

    app.scope(async || {
        rebuild_database(&app).await;
        let family = Space::factory().being_deleted().create().await?;
        app.travel(30.days());
        // The erasure read the space just before...
        Space::query().update().erase_at(None::<Timestamp>).await?;

        assert!(!space_deletion::erase(family.clone()).await?);
        assert!(Space::find(family.id).await?.is_some());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_emails_about_an_erased_space_are_erased_too() -> laravel::Result<()> {
    let app = app_with("test_erasure_emails");

    app.scope(async || {
        rebuild_database(&app).await;
        let _disks = (storage::fake("local")?, storage::fake("public")?);
        let ann = install(Locale::En).await?;
        let family = Space::factory().create().await?;
        memberships::add(&ann, &family, Role::Manager).await?;
        invitations::invite(&ann, &family, "lou@example.com", Role::Reader)
            .await?
            .unwrap();
        app.command("queue:work --stop-when-empty --max-jobs=1")
            .await
            .assert_successful();
        space_deletion::delete(&ann, &family, &family.name).await?.unwrap();
        // The email of the invitation, then the one about the deletion. Laravel encrypts what they say...
        assert_eq!(traces(&family).await?["jobs"], 2);

        app.travel(30.days());
        app.command("spaces:erase").await.assert_successful();

        let left = db::connection("admin")?
            .query("SELECT count(*) FROM jobs")
            .scalar::<i64>()
            .await?;
        assert_eq!(left, Some(0));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_job_does_nothing_once_its_space_is_deleted() -> laravel::Result<()> {
    let app = app_with("test_erasure_job");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let family = Space::factory().create().await?;
        family.run(async { RecordInJournal.dispatch().await.map(drop) }).await?;
        delete(&family).await?;

        app.command("queue:work --stop-when-empty").await.assert_successful();

        assert_eq!(family.run(async { JournalEntry::query().count().await }).await?, 0);
        let left = traces(&family).await?;
        assert_eq!((left["jobs"], left["failed_jobs"]), (0, 0));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_erasure_runs_every_day(app: Application) {
    app.command("schedule:list")
        .await
        .assert_output_contains("spaces:erase")
        .assert_output_contains("0 8 * * *");
}

/// Without the action of a superadmin, whose journal entry the counts would include.
async fn delete(space: &Space) -> laravel::Result<()> {
    Space::query()
        .filter(Space::id.eq(space.id))
        .update()
        .erase_at(laravel::now().timestamp() + Space::TIME_TO_RESTORE)
        .await
        .map(drop)
}

#[derive(Queueable)]
struct RecordInJournal;

#[job]
impl RecordInJournal {
    fn middleware(&self) -> impl IntoMiddleware {
        of_space()
    }

    async fn handle(self) -> laravel::Result<()> {
        create!(JournalEntry { action: "ran a job" }).await.map(drop)
    }
}

#[derive(Queueable)]
struct Fail;

#[job(tries = 1)]
impl Fail {
    fn middleware(&self) -> impl IntoMiddleware {
        of_space()
    }

    async fn handle(self) -> laravel::Result<()> {
        Err(laravel::Error::msg("this job always fails"))
    }
}
