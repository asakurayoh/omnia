use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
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
        .refresh_database()
}

/// The honeypot's fields as the page in `response` renders them: the empty trap, then the token.
pub fn honeypot_fields(response: &TestResponse) -> [(String, String); 2] {
    let page = response.assert_inertia();
    let honeypot = page.prop("honeypot").expect("the page renders the honeypot");
    let field = |key: &str| honeypot[key].as_str().expect("a honeypot field").to_owned();

    [
        (field("name_field"), String::new()),
        (field("timing_field"), field("token")),
    ]
}

/// The fields the code form on the page in `response` submits to ask for a code for `email`.
pub fn code_form(response: &TestResponse, email: &str) -> Vec<(String, String)> {
    let mut fields = vec![("email".to_owned(), email.to_owned())];
    fields.extend(honeypot_fields(response));

    fields
}

/// The fields the login page submits to ask for a code for `email`.
pub async fn login_form(app: &Application, email: &str) -> Vec<(String, String)> {
    code_form(&app.get("/login").await, email)
}
