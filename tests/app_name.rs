use laravel::Application;
use laravel::config::Env;

/// An application that reads `vars` alone, without the `.env` file.
fn app_with(vars: &[(&str, &str)]) -> Application {
    let base_path = ("APP_BASE_PATH", env!("CARGO_MANIFEST_DIR"));
    app::configure()
        .replace_env(Env::from_iter(vars.iter().copied().chain([base_path])))
        .create()
}

#[test]
fn the_application_and_the_sender_of_its_emails_are_named_omnia() {
    let app = app_with(&[]);

    assert_eq!(app.config().app.name, "Omnia");
    assert_eq!(app.config().mail.from.name(), Some("Omnia"));
}

#[test]
fn app_name_does_not_rename_the_application() {
    let app = app_with(&[("APP_NAME", "Bookings")]);

    assert_eq!(app.config().app.name, "Omnia");
    assert_eq!(app.config().mail.from.name(), Some("Omnia"));
}

#[test]
fn mail_from_name_still_names_the_sender() {
    let app = app_with(&[("MAIL_FROM_NAME", "Omnia Support")]);

    assert_eq!(app.config().app.name, "Omnia");
    assert_eq!(app.config().mail.from.name(), Some("Omnia Support"));
}

#[test]
fn an_empty_mail_from_name_leaves_omnia() {
    let app = app_with(&[("MAIL_FROM_NAME", "")]);

    assert_eq!(app.config().mail.from.name(), Some("Omnia"));
}
