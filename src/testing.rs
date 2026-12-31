use std::fs;
use std::path::Path;

use laravel::config::database::ConnectionConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::http::Method;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;
use tenancy::prelude::*;

use crate::models::{Installation, JournalEntry, Space, User};
use crate::support::locale::Locale;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    configure_without_database().refresh_database()
}

/// Create an application whose writes are committed, on a database of its own: start with `rebuild_database`.
///
/// Tests that a space can't see another's rows need it: `refresh_database` gives each space its own transaction, which
/// hides its rows from the others even without row-level security.
pub fn create_committing(database: &'static str) -> Application {
    configure_committing(database).create()
}

pub fn configure_committing(database: &'static str) -> ApplicationBuilder {
    configure_without_database().with_config(move |config, env| {
        let url = env.get::<String>("DATABASE_URL").expect("DATABASE_URL is set");
        let (server, _) = url.rsplit_once('/').expect("DATABASE_URL names a database");
        let connection = ConnectionConfig::new(format!("{server}/{database}"));
        config.database.add_connection("postgres", connection);
    })
}

/// Create the application's database again, empty.
pub async fn rebuild_database(app: &Application) {
    app.command("migrate:fresh --force --database postgres")
        .await
        .assert_successful();
}

/// For the tests that change `APP_ENV`: the database is only refreshed in the `testing` environment.
pub fn configure_without_database() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("MAIL_MAILER", "log"),
        ("OTEL_SDK_DISABLED", "true"),
        ("QUEUE_CONNECTION", "sync"),
        ("SEARCH_ENGINE", "database"),
        ("SESSION_DRIVER", "memory"),
        ("SMS_SENDER", "log"),
        ("WORKFLOW_STORE", "memory"),
    ])
}

/// Create an application in the `local` environment, which has the development tools of `/_dev`.
pub fn create_local() -> Application {
    configure_without_database().with_env("APP_ENV", "local").create()
}

/// The source code in a directory of the project, without its tests, for the checks that Rust can't do by itself.
pub fn sources(directory: &str, extensions: &[&str]) -> String {
    fn read(directory: &Path, extensions: &[&str], sources: &mut String) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if !path.ends_with("tests") {
                    read(&path, extensions, sources);
                }
            } else if path
                .extension()
                .is_some_and(|extension| extensions.iter().any(|wanted| extension == *wanted))
            {
                sources.push_str(&fs::read_to_string(path).unwrap());
            }
        }
    }

    let mut sources = String::new();
    read(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(directory),
        extensions,
        &mut sources,
    );
    sources
}

/// Finish the setup, as the pages require, and return the superadmin.
pub async fn install(language: Locale) -> laravel::Result<User> {
    let mut installation = Installation::current().await?;
    update!(installation {
        language: language,
        installed_at: laravel::now()
    })
    .await?;

    User::factory().superadmin().create().await
}

/// The entries of the journal of a space, the oldest first.
pub async fn journal_entries(space: &Space) -> laravel::Result<Vec<JournalEntry>> {
    space
        .run(async { JournalEntry::query().order_by(JournalEntry::position).get().await })
        .await
}

/// The journal of a space, the oldest entry first: who, what, and the details.
pub async fn journal(space: &Space) -> laravel::Result<Vec<(Option<String>, String, Value)>> {
    Ok(journal_entries(space)
        .await?
        .into_iter()
        .map(|entry| (entry.user_name, entry.action, entry.details))
        .collect())
}

/// Every method and address of the routes, except `HEAD`.
pub async fn routes(app: &Application) -> laravel::Result<Vec<(Method, String)>> {
    let list = app.command("route:list --json").await;
    let routes: Vec<Value> = serde_json::from_str(list.output())?;

    Ok(routes
        .iter()
        .filter_map(|route| Some((route["methods"].as_array()?, route["uri"].as_str()?)))
        .flat_map(|(methods, uri)| {
            methods
                .iter()
                .filter_map(Value::as_str)
                .filter(|method| *method != "HEAD")
                .map(|method| (method.parse().unwrap(), uri.to_owned()))
        })
        .collect())
}
