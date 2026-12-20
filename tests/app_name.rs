use laravel::Application;
use laravel::config::Env;

/// An application that reads `vars` alone, without the `.env` file, which names the application.
fn app_with(vars: &[(&str, &str)]) -> Application {
    let base_path = ("APP_BASE_PATH", env!("CARGO_MANIFEST_DIR"));
    app::configure()
        .replace_env(Env::from_iter(vars.iter().copied().chain([base_path])))
        .create()
}

#[test]
fn the_application_is_named_omnia_without_app_name() {
    let app = app_with(&[]);

    assert_eq!(app.config().app.name, "Omnia");
    assert_eq!(app.config().mail.from.name(), Some("Omnia"));
}

#[test]
fn app_name_renames_the_application() {
    let app = app_with(&[("APP_NAME", "Bookings")]);

    assert_eq!(app.config().app.name, "Bookings");
    assert_eq!(app.config().mail.from.name(), Some("Bookings"));
}

#[test]
fn mail_from_name_still_names_the_sender() {
    let app = app_with(&[("MAIL_FROM_NAME", "Omnia Support")]);

    assert_eq!(app.config().app.name, "Omnia");
    assert_eq!(app.config().mail.from.name(), Some("Omnia Support"));
}
