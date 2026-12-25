use laravel::Application;
use laravel::crypt::{Cipher, Encrypter};
use laravel::db::{self, values};
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::{self, HttpFake};
use laravel::mail::MailFake;
use laravel::model::{create, update};
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::Activity;
use url::Url;

use crate::actions::isbn_table::FILE_URL;
use crate::mail::{ConfirmEmailChange, EmailChangeRequested, LoginCode};
use crate::models::{Assistant, Setting, User};
use crate::support::tokens;

/// Where the test applications find `public/`, `resources/` and `storage/`.
const BASE_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app");

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    without_database().refresh_database()
}

/// An application whose writes are committed to a database of its own, for a test of what several connections do at
/// once. The test migrates it first, with `migrate:fresh --force`, which creates it when it's missing; `name` tells it
/// apart from those of the other tests, which run at the same time.
pub fn committing(name: &str) -> Application {
    without_database()
        .with_env("DATABASE_URL", committing_url(name))
        .create()
}

/// An application as on a server whose public address is `url`, installed correctly but for `vars`, on the database
/// that [`committing`] names: in production, nothing refreshes the usual one.
pub fn on_server(name: &str, url: &str, vars: &[(&str, &str)]) -> Application {
    without_database()
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_DEBUG", "false"),
            ("APP_URL", url),
            ("SESSION_DRIVER", "database"),
            ("CACHE_STORE", "database"),
            ("MAIL_MAILER", "resend"),
            ("RESEND_API_KEY", "re_test"),
        ])
        .with_env("DATABASE_URL", committing_url(name))
        .with_envs(vars.iter().copied())
        .create()
}

fn committing_url(name: &str) -> String {
    let mut url = database_url();
    url.set_path(&format!("{}_committing_{name}", url.path()));

    url.into()
}

fn database_url() -> Url {
    std::env::var("DATABASE_URL")
        .expect("DATABASE_URL is set")
        .parse()
        .expect("DATABASE_URL is an address")
}

/// An application that keeps its sessions in the database, as on a server.
pub fn database_sessions() -> Application {
    with_sessions_in("database")
}

/// An application that keeps its sessions with `driver`, instead of in memory.
pub fn with_sessions_in(driver: &str) -> Application {
    configure().with_env("SESSION_DRIVER", driver).create()
}

/// An application whose database server doesn't answer, at an address whose parts no page may show.
pub fn unreachable_database() -> Application {
    without_database()
        .with_env(
            "DATABASE_URL",
            "postgres://hidden-user:hidden-password@127.0.0.1:1/hidden-database",
        )
        .create()
}

/// An application whose `DATABASE_URL` is that of the tests, but for its `password`, its `database` or its `port`.
pub fn database_with_wrong(part: &str) -> Application {
    let mut url = database_url();
    match part {
        "password" => url.set_password(Some("wrong")).expect("an address with a user"),
        "database" => url.set_path("missing_database"),
        "port" => url.set_port(Some(1)).expect("an address with a port"),
        _ => panic!("DATABASE_URL has no {part} to change"),
    }

    without_database().with_env("DATABASE_URL", url.as_str()).create()
}

fn without_database() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        // With a built interface, whether or not this checkout has one, and a storage folder of its own.
        ("APP_BASE_PATH", BASE_PATH),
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

/// The code of the last sign-in email sent.
pub fn last_login_code(mail: &MailFake) -> String {
    let queued = mail.queued::<LoginCode>();

    queued.last().expect("a queued code").mailable().code.clone()
}

/// Sign in as `email` with a one-time code, and return the response that carries the signed-in session.
pub async fn sign_in(app: &Application, mail: &MailFake, email: &str) -> TestResponse {
    let requested = app.post("/login/code").form(&login_form(app, email).await).await;
    let code = last_login_code(mail);

    app.post("/login")
        .with_cookies_from(&requested)
        .form([("code", code.as_str())])
        .await
}

/// Keep a copy of the signed-in rows of `sessions`, for [`restore_sessions`].
pub async fn copy_sessions() -> laravel::Result<()> {
    db::query!(
        "CREATE TEMPORARY TABLE copied_sessions ON COMMIT DROP AS SELECT * FROM sessions WHERE user_id IS NOT NULL"
    )
    .statement()
    .await?;

    Ok(())
}

/// Put back the deleted rows of `sessions` that [`copy_sessions`] kept, as a sign-in under way would save its own after
/// the deletion.
pub async fn restore_sessions() -> laravel::Result<()> {
    db::query!("INSERT INTO sessions SELECT * FROM copied_sessions")
        .statement()
        .await?;

    Ok(())
}

/// A test application as in the local environment, with the dev toolbar: `APP_ENV` must stay `testing` in tests.
pub fn local() -> Application {
    configure().with_env("DEV_TOOLBAR_IN_TESTS", "true").create()
}

/// The path of `url`, such as a link from a queued email, to request it in a test.
pub fn path_of(url: &str) -> String {
    let origin = url.find("://").map_or(0, |scheme| scheme + 3);

    url[url[origin..].find('/').expect("a path") + origin..].to_owned()
}

/// Save a Google client, limited to the Workspace `domain` if any, without asking Google.
pub async fn with_google(domain: Option<&str>) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings {
        google_client_id: "123-abc.apps.googleusercontent.com",
        google_client_secret: "secret",
        google_domain: domain,
    })
    .await?;

    Ok(())
}

/// Encrypt the saved secrets again with another key, as if `APP_KEY` changed and the old one was lost: no key decrypts
/// them anymore.
pub async fn lose_app_key() -> laravel::Result<()> {
    let settings = Setting::current().await?;
    let other_key = Encrypter::new(Encrypter::generate_key(Cipher::Aes256Cbc), Cipher::Aes256Cbc)?;
    let lost = |secret: Option<&str>| secret.map(|secret| other_key.encrypt_string(secret)).transpose();

    Setting::row()
        .update_values(values! {
            setup_token: lost(settings.setup_token.as_deref().map(String::as_str))?,
            google_client_secret: lost(settings.google_client_secret.as_deref().map(String::as_str))?,
        })
        .await?;

    Ok(())
}

/// Where Google checks an OAuth client, as `client::fake` matches it.
pub const GOOGLE_TOKEN_URL: &str = "oauth2.googleapis.com/token";

/// Fake Google's answer to the made-up code that checks a client, as it gives it to a client it knows.
pub fn google_accepts() -> HttpFake {
    google_answers(400, "invalid_grant", "Malformed auth code.")
}

/// Fake Google's answer to the client check: `status`, with its OAuth `error` and `description`.
pub fn google_answers(status: u16, error: &str, description: &str) -> HttpFake {
    client::fake().with(
        GOOGLE_TOKEN_URL,
        client::response()
            .status(status)
            .json(json!({ "error": error, "error_description": description })),
    )
}

/// Fake the ISBN agency's answer with `file`; any other request fails.
pub fn isbn_agency(file: &str) -> HttpFake {
    client::fake()
        .with(FILE_URL, client::response().body(file.to_owned()))
        .prevent_stray_requests()
}

/// The date of an ISBN agency's file made in that many days, as it writes it. One of today is never older than the table
/// Omnia ships with.
pub fn isbn_file_date(days: i64) -> String {
    laravel::now()
        .plus(days.days())
        .strftime("%a, %d %b %Y %H:%M:%S UTC")
        .to_string()
}

/// The ISBN agency's file, in its shape, with one `group`. Each of the `rules` is a range and its publishers' length.
pub fn isbn_file(date: &str, group: &str, rules: &[(&str, usize)]) -> String {
    let rules: String = rules
        .iter()
        .map(|(range, length)| format!("<Rule>\n<Range>{range}</Range>\n<Length>{length}</Length>\n</Rule>\n"))
        .collect();

    format!(
        r"<?xml version='1.0' encoding='utf-8'?>
<!DOCTYPE ISBNRangeMessage [
<!ELEMENT ISBNRangeMessage (MessageSource?, MessageSerialNumber?, MessageDate, EAN.UCCPrefixes, RegistrationGroups) >
<!ELEMENT MessageDate (#PCDATA) >
]>
<ISBNRangeMessage>
  <MessageSource>International ISBN Agency</MessageSource>
  <MessageDate>{date}</MessageDate>
  <EAN.UCCPrefixes></EAN.UCCPrefixes>
  <RegistrationGroups>
    <Group>
      <Prefix>{group}</Prefix>
      <Agency><![CDATA[French language]]></Agency>
      <Rules>{rules}</Rules>
    </Group>
  </RegistrationGroups>
</ISBNRangeMessage>"
    )
}

/// Ask, as `user`, to change their email to `email`, and return the path of the link emailed to the new address.
pub async fn request_change(app: &Application, mail: &MailFake, user: &User, email: &str) -> String {
    app.put("/profile")
        .acting_as(user)
        .form([("name", user.name.as_str()), ("email", email)])
        .await
        .assert_redirect_to("/profile");

    let queued = mail.queued::<ConfirmEmailChange>();

    path_of(&queued.last().expect("a queued confirmation link").mailable().url)
}

/// The path of the "It wasn't me" link of the last warning sent to an old address.
pub fn revert_link(mail: &MailFake) -> String {
    let queued = mail.queued::<EmailChangeRequested>();

    path_of(&queued.last().expect("a queued warning").mailable().url)
}

/// Every entry of the activity log, oldest first.
pub async fn activities() -> laravel::Result<Vec<Activity>> {
    Activity::query().order_by(Activity::id).get().await
}

/// The newest entry of the activity log.
pub async fn last_activity() -> laravel::Result<Activity> {
    Ok(activities().await?.pop().expect("an activity"))
}

/// The files of every image on the disk, which the test fakes, in order.
pub async fn image_files() -> laravel::Result<Vec<String>> {
    let mut files: Vec<String> = storage::all_files("images")?.try_collect().await?;
    files.sort();

    Ok(files)
}

/// Let users connect AI assistants.
pub async fn enable_assistants() -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings {
        assistants_enabled: true
    })
    .await?;

    Ok(())
}

/// The address of the document of a made-up AI assistant, which is also its client ID.
pub const ASSISTANT_ID: &str = "https://assistant.example/client.json";

/// Where that assistant takes users back.
pub const ASSISTANT_CALLBACK: &str = "https://assistant.example/callback";

/// Fake the document of the assistant; any other request fails.
pub fn assistant_document() -> HttpFake {
    client::fake()
        .with(
            ASSISTANT_ID,
            json!({
                "client_id": ASSISTANT_ID,
                "client_name": "Claude",
                "redirect_uris": [ASSISTANT_CALLBACK, "http://localhost/callback"],
            }),
        )
        .prevent_stray_requests()
}

/// An assistant connected to the account of `user`, with its access token.
pub async fn connected_assistant(user: &User, can_write: bool) -> laravel::Result<(Assistant, String)> {
    let token = tokens::random();
    let assistant = create!(Assistant {
        user_id: user.id,
        client_id: ASSISTANT_ID,
        name: "Claude",
        can_write,
        hashed_access_token: tokens::hashed(&token),
        access_token_expires_at: laravel::now().plus(1.hour()),
        hashed_refresh_family: tokens::hashed(&tokens::random()),
        hashed_refresh_token: tokens::hashed(&tokens::random()),
        last_used_at: laravel::now(),
    })
    .await?;

    Ok((assistant, token))
}

/// Send a message to the MCP server with the access token of an assistant.
pub async fn mcp(app: &Application, token: &str, method: &str, params: Value) -> TestResponse {
    app.post("/mcp")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
        .header("authorization", format!("Bearer {token}"))
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", "2025-06-18")
        .await
}

/// Call a tool of the MCP server: its answer, or why it refused.
pub async fn call_tool(app: &Application, token: &str, name: &str, arguments: Value) -> Result<String, String> {
    let response = mcp(
        app,
        token,
        "tools/call",
        json!({ "name": name, "arguments": arguments }),
    )
    .await;
    let result = response.assert_ok().json()["result"].clone();
    let text = result["content"][0]["text"].as_str().expect("a text").to_owned();

    if result["isError"] == true { Err(text) } else { Ok(text) }
}
