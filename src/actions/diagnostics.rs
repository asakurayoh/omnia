//! What an installation needs to work: each check says what is wrong, never the raw error, which goes to the logs.

use std::collections::HashSet;

use laravel::config::app::App;
use laravel::config::cache::StoreConfig;
use laravel::config::session::Driver;
use laravel::crypt::{Encrypter, KeyError};
use laravel::db::{self, DatabaseError};
use laravel::prelude::*;
use laravel::task;
use url::Url;

use crate::actions::images;
use crate::models::{SavedSettings, Setting};
use crate::support::mail;

include!(concat!(env!("OUT_DIR"), "/migrations.rs"));

/// The migrations of the packages, which `build.rs` can't list.
const PACKAGE_MIGRATIONS: [&str; 1] = ["2026_11_30_000000_create_activity_log"];

/// PostgreSQL 18, as `server_version_num` writes it.
const OLDEST_POSTGRES: i32 = 180_000;
const UNDEFINED_TABLE: &str = "42P01";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    EncryptionKey,
    Database,
    Tables,
    Secrets,
    Interface,
    Images,
    SessionsAndCache,
    Address,
    SignIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Correct,
    Problem(Problem),
    /// It can't be checked until this other one is correct.
    Needs(Check),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    MissingKey,
    InvalidKey,
    InvalidPreviousKey,
    DatabaseUnreachable,
    DatabaseRefused,
    DatabaseMissing,
    DatabaseTooOld,
    DatabaseFailed,
    TablesMissing,
    TablesOutdated,
    UnreadableSecrets { setup_token: bool, google: bool },
    InterfaceMissing,
    ImagesNotWritable,
    VolatileStores { sessions: bool, cache: bool },
    WrongAddress,
    LostHttps,
    NoSignIn,
}

/// The state of every check, in the order of the page.
pub struct Report(Vec<(Check, State)>);

impl Report {
    pub fn checks(&self) -> &[(Check, State)] {
        &self.0
    }

    pub fn problems(&self) -> usize {
        self.0
            .iter()
            .filter(|(_, state)| matches!(state, State::Problem(_)))
            .count()
    }

    pub fn state(&self, check: Check) -> State {
        self.0
            .iter()
            .find(|(listed, _)| *listed == check)
            .map(|(_, state)| *state)
            .expect("every check is in the report")
    }
}

/// The names of every migration that a complete database has run.
pub fn migrations() -> impl Iterator<Item = &'static str> {
    MIGRATIONS.iter().copied().chain(PACKAGE_MIGRATIONS)
}

/// Run every check but the database's, whose state is given: it's the slow one, and callers need it first. `origin` is
/// the address the page was opened at.
pub async fn run(database: State, origin: &str) -> Report {
    let config = laravel::config();
    let production = config.app.env.is_production();
    let key = encryption_key(&config.app);
    let tables = match database {
        State::Correct => tables().await,
        _ => State::Needs(Check::Database),
    };
    let settings = match tables {
        State::Correct => saved_settings().await,
        _ => Err(State::Needs(Check::Tables)),
    };

    Report(vec![
        (Check::EncryptionKey, key),
        (Check::Database, database),
        (Check::Tables, tables),
        (Check::Secrets, secrets(key, settings.as_ref())),
        (Check::Interface, interface(&config.app)),
        (Check::Images, images().await),
        (
            Check::SessionsAndCache,
            sessions_and_cache(
                production,
                &config.session.driver,
                config.cache.stores.get(&config.cache.default),
            ),
        ),
        (Check::Address, address(production, &config.app.url, origin)),
        (Check::SignIn, sign_in(settings.as_ref())),
    ])
}

/// Whether Omnia can use its database.
pub async fn database() -> State {
    let version = db::query!("SELECT current_setting('server_version_num')::int").scalar::<i32>();
    let version = match task::timeout(5.seconds(), version).await {
        Ok(Ok(version)) => version,
        Ok(Err(error)) => return State::Problem(logged(&error, database_problem(&error))),
        Err(error) => return State::Problem(logged(&error, Problem::DatabaseUnreachable)),
    };

    version.map_or(State::Problem(Problem::DatabaseFailed), supported)
}

fn supported(version: i32) -> State {
    if version >= OLDEST_POSTGRES {
        State::Correct
    } else {
        State::Problem(Problem::DatabaseTooOld)
    }
}

/// Whether the database answers queries, even if something is wrong with it.
pub fn answers(database: State) -> bool {
    matches!(database, State::Correct | State::Problem(Problem::DatabaseTooOld))
}

fn database_problem(error: &laravel::Error) -> Problem {
    let Some(error) = error.downcast_ref::<DatabaseError>() else {
        return Problem::DatabaseFailed;
    };
    if error.is_lost_connection() {
        return Problem::DatabaseUnreachable;
    }

    match error {
        DatabaseError::Io(_) | DatabaseError::PoolTimedOut => Problem::DatabaseUnreachable,
        DatabaseError::Database(server) => match server.code.as_deref() {
            // A wrong user or password, or a user without access to the database.
            Some("28P01" | "28000" | "42501") => Problem::DatabaseRefused,
            Some("3D000") => Problem::DatabaseMissing,
            _ => Problem::DatabaseFailed,
        },
        _ => Problem::DatabaseFailed,
    }
}

fn encryption_key(app: &App) -> State {
    match Encrypter::from_config(app) {
        Ok(_) => State::Correct,
        Err(KeyError::Missing) => State::Problem(Problem::MissingKey),
        Err(KeyError::InvalidPreviousKey { .. }) => State::Problem(Problem::InvalidPreviousKey),
        Err(_) => State::Problem(Problem::InvalidKey),
    }
}

async fn tables() -> State {
    let ran = match db::table("migrations").pluck::<String>("migration").await {
        Ok(ran) => ran.into_iter().collect::<HashSet<_>>(),
        Err(error) => {
            let missing = error
                .downcast_ref::<DatabaseError>()
                .and_then(DatabaseError::as_server_error)
                .is_some_and(|server| server.code.as_deref() == Some(UNDEFINED_TABLE));

            return State::Problem(if missing {
                Problem::TablesMissing
            } else {
                logged(&error, Problem::DatabaseFailed)
            });
        }
    };

    if ran.is_empty() {
        State::Problem(Problem::TablesMissing)
    } else if migrations().all(|migration| ran.contains(migration)) {
        State::Correct
    } else {
        State::Problem(Problem::TablesOutdated)
    }
}

async fn saved_settings() -> Result<SavedSettings, State> {
    Setting::saved()
        .await
        .map_err(|error| State::Problem(logged(&error, Problem::DatabaseFailed)))
}

fn secrets(key: State, settings: Result<&SavedSettings, &State>) -> State {
    let settings = match settings {
        Ok(settings) => settings,
        Err(state) => return *state,
    };
    if key != State::Correct {
        return State::Needs(Check::EncryptionKey);
    }

    let setup_token = matches!(settings.setup_token(), Ok(Some(Err(_))) | Err(_));
    let google = matches!(settings.google_secret(), Ok(Some(Err(_))) | Err(_));
    if setup_token || google {
        State::Problem(Problem::UnreadableSecrets { setup_token, google })
    } else {
        State::Correct
    }
}

/// Outside production, Vite's development server serves the interface instead, and `public/hot` says that it runs.
fn interface(app: &App) -> State {
    let served = !app.env.is_production() && app.public_path("hot").exists();
    let built = ["build/.vite/manifest.json", "build/manifest.json"]
        .iter()
        .any(|manifest| app.public_path(manifest).is_file());

    if served || built {
        State::Correct
    } else {
        State::Problem(Problem::InterfaceMissing)
    }
}

async fn images() -> State {
    match images::try_writing().await {
        Ok(()) => State::Correct,
        Err(error) => State::Problem(logged(&error, Problem::ImagesNotWritable)),
    }
}

fn sessions_and_cache(production: bool, sessions: &Driver, cache: Option<&StoreConfig>) -> State {
    let sessions = *sessions != Driver::Database;
    let cache = !matches!(cache, Some(StoreConfig::Database(_)));

    if production && (sessions || cache) {
        State::Problem(Problem::VolatileStores { sessions, cache })
    } else {
        State::Correct
    }
}

fn address(production: bool, expected: &str, origin: &str) -> State {
    if !production {
        return State::Correct;
    }
    let (Ok(expected), Ok(origin)) = (Url::parse(expected), Url::parse(origin)) else {
        return State::Problem(Problem::WrongAddress);
    };

    if expected.origin() == origin.origin() {
        State::Correct
    } else if expected.scheme() == "https" && origin.scheme() == "http" && expected.host() == origin.host() {
        State::Problem(Problem::LostHttps)
    } else {
        State::Problem(Problem::WrongAddress)
    }
}

fn sign_in(settings: Result<&SavedSettings, &State>) -> State {
    if mail::delivers() {
        return State::Correct;
    }

    match settings {
        Ok(settings) if settings.has_google() => State::Correct,
        Ok(_) => State::Problem(Problem::NoSignIn),
        Err(state) => *state,
    }
}

/// The page never shows the error, so the logs must.
fn logged(error: &dyn std::fmt::Display, problem: Problem) -> Problem {
    tracing::error!(%error, ?problem, "A diagnostics check failed");

    problem
}

#[cfg(test)]
mod tests {
    use laravel::config::cache::StoreConfig;
    use laravel::config::session::Driver;

    use super::{Problem, State, address, sessions_and_cache, supported};

    const ADDRESS: &str = "https://omnia.example.com";

    #[test]
    fn postgres_18_is_the_oldest_supported() {
        assert_eq!(supported(180_000), State::Correct);
        assert_eq!(supported(170_006), State::Problem(Problem::DatabaseTooOld));
    }

    #[test]
    fn the_address_of_the_page_must_be_the_public_one() {
        assert_eq!(address(true, "https://omnia.example.com/", ADDRESS), State::Correct);
        assert_eq!(address(true, "https://omnia.example.com:443", ADDRESS), State::Correct);
        for wrong in [
            "https://other.example.com",
            "https://omnia.example.com:8443",
            "omnia.example.com",
        ] {
            assert_eq!(address(true, wrong, ADDRESS), State::Problem(Problem::WrongAddress));
        }
    }

    #[test]
    fn https_lost_behind_the_proxy_is_told_apart() {
        assert_eq!(
            address(true, ADDRESS, "http://omnia.example.com"),
            State::Problem(Problem::LostHttps)
        );
        assert_eq!(
            address(true, "http://omnia.example.com", ADDRESS),
            State::Problem(Problem::WrongAddress)
        );
    }

    #[test]
    fn any_address_does_outside_production() {
        assert_eq!(address(false, ADDRESS, "http://127.0.0.1:8000"), State::Correct);
    }

    #[test]
    fn sessions_and_cache_must_last_in_production_only() {
        let memory = Some(&StoreConfig::Memory);

        assert_eq!(
            sessions_and_cache(true, &Driver::Database, memory),
            State::Problem(Problem::VolatileStores {
                sessions: false,
                cache: true
            })
        );
        assert_eq!(
            sessions_and_cache(true, &Driver::Cookie, None),
            State::Problem(Problem::VolatileStores {
                sessions: true,
                cache: true
            })
        );
        assert_eq!(sessions_and_cache(false, &Driver::Cookie, memory), State::Correct);
    }
}
