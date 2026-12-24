use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};
use laravel::prelude::*;

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel")
                // Compiling a query takes longer than running any of Omnia's.
                .initialize("SET jit = off")
                // The framework's 30 seconds would delay the diagnostics page as much when the server is down.
                .acquire_timeout(5.seconds()),
        )
        .apply_env(env);

    database
}
