use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            // Compiling a query takes longer than running any of Omnia's.
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel").initialize("SET jit = off"),
        )
        .apply_env(env);

    database
}
