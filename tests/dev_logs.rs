use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::actions::dev_logs::SHOWN;
use laravel::testing::prelude::*;
use serde_json::Value;

const YESTERDAY: &str = "laravel.2026-12-24.log";

const TODAY: &str = "laravel.2026-12-25.log";

/// The dev toolbar's application, with a folder of logs of its own, since the tests run at once, that
/// holds `files`.
fn with_logs(files: &[(&str, &[Value])]) -> Application {
    static CREATED: AtomicUsize = AtomicUsize::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("dev_logs")
        .join(CREATED.fetch_add(1, Ordering::Relaxed).to_string());
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("the logs of the last run are deleted");
    }
    for (name, lines) in files {
        fs::create_dir_all(&folder).expect("a folder of logs");
        let lines: String = lines.iter().map(|line| format!("{line}\n")).collect();
        fs::write(folder.join(name), lines).expect("a file of logs");
    }

    app::testing::configure()
        .with_env("DEV_TOOLBAR_IN_TESTS", "true")
        .with_config(move |config, _| config.logging.path.clone_from(&folder))
        .create()
}

fn line(level: &str, message: &str) -> Value {
    json!({ "time": "2026-12-25T13:00:09.000001Z", "level": level, "message": message, "target": "app::tests" })
}

/// What the page itself logs each time it refreshes.
fn refresh() -> Value {
    let mut line = line("info", "GET /_dev/logs 200");
    line["request"] = json!({ "id": "1", "method": "GET", "path": "/_dev/logs" });

    line
}

fn without_logs() -> Application {
    with_logs(&[])
}

#[laravel::test(app = without_logs)]
async fn the_page_is_empty_until_something_is_logged(app: Application) -> laravel::Result<()> {
    app.get("/_dev/logs")
        .await
        .assert_inertia()
        .component("Dev/Logs")
        .has_count("entries", 0);

    Ok(())
}

fn over_two_days() -> Application {
    with_logs(&[
        ("laravel.2026-12-23.log", &[line("info", "Too old")]),
        (YESTERDAY, &[line("info", "First")]),
        (
            TODAY,
            &[line("info", "Second"), json!("not an entry"), line("info", "Third")],
        ),
    ])
}

#[laravel::test(app = over_two_days)]
async fn the_newest_entries_of_the_last_two_files_come_first(app: Application) -> laravel::Result<()> {
    app.get("/_dev/logs")
        .await
        .assert_inertia()
        .has_count("entries", 3)
        .equals("entries.0.message", "Third")
        .equals("entries.1.message", "Second")
        .equals("entries.2.message", "First");

    Ok(())
}

fn with_an_error() -> Application {
    let mut request = line("info", "Request handled");
    request["request"] = json!({ "id": "2", "method": "POST", "path": "/login" });
    request["fields"] = json!({ "status": 302 });
    let mut failure = line("error", "The email was refused");
    failure["job"] = json!({ "name": "mail.send", "queue": "default" });
    failure["error"] = json!({ "causes": ["Timed out", "Connection lost"] });

    with_logs(&[(TODAY, &[request, line("warning", "Slow"), failure, refresh()])])
}

#[laravel::test(app = with_an_error)]
async fn an_entry_says_where_it_comes_from(app: Application) -> laravel::Result<()> {
    app.get("/_dev/logs")
        .await
        .assert_inertia()
        .has_count("entries", 3)
        .equals("entries.0.source", "mail.send")
        .equals("entries.0.details", json!([["causes", "Timed out, Connection lost"]]))
        .equals("entries.1.source", json!(null))
        .equals("entries.2.source", "POST /login")
        .equals("entries.2.details", json!([["status", "302"]]));

    Ok(())
}

#[laravel::test(app = with_an_error)]
async fn entries_are_filtered_by_level_and_text(app: Application) -> laravel::Result<()> {
    for (query, messages) in [
        ("level=warning", vec!["The email was refused", "Slow"]),
        ("level=error", vec!["The email was refused"]),
        ("search=/LOGIN", vec!["Request handled"]),
        ("search=timed", vec!["The email was refused"]),
        ("level=error&search=slow", vec![]),
    ] {
        let response = app.get(format!("/_dev/logs?{query}")).await;
        let page = response.assert_inertia();
        page.has_count("entries", messages.len());
        for (index, message) in messages.into_iter().enumerate() {
            page.equals(&format!("entries.{index}.message"), message);
        }
    }

    Ok(())
}

fn with_more_than_the_page_shows() -> Application {
    let lines: Vec<_> = (0..=SHOWN).map(|n| line("info", &n.to_string())).collect();

    with_logs(&[(TODAY, &lines)])
}

#[laravel::test(app = with_more_than_the_page_shows)]
async fn the_page_shows_only_the_latest_entries(app: Application) -> laravel::Result<()> {
    app.get("/_dev/logs")
        .await
        .assert_inertia()
        .has_count("entries", SHOWN)
        .equals("entries.0.message", SHOWN.to_string())
        .equals(&format!("entries.{}.message", SHOWN - 1), "1");

    Ok(())
}

fn left_open_for_hours() -> Application {
    let mut lines = vec![line("info", "Before")];
    lines.resize_with(10_000, refresh);

    with_logs(&[(TODAY, &lines)])
}

#[laravel::test(app = left_open_for_hours)]
async fn a_page_left_open_does_not_push_the_entries_out(app: Application) -> laravel::Result<()> {
    app.get("/_dev/logs")
        .await
        .assert_inertia()
        .has_count("entries", 1)
        .equals("entries.0.message", "Before");

    Ok(())
}

fn with_a_huge_file() -> Application {
    let huge = line("info", &"é".repeat(5 * 1024 * 1024));

    with_logs(&[(TODAY, &[huge, line("info", "Last")])])
}

#[laravel::test(app = with_a_huge_file)]
async fn an_entry_cut_by_the_reading_limit_is_left_out(app: Application) -> laravel::Result<()> {
    app.get("/_dev/logs")
        .await
        .assert_inertia()
        .has_count("entries", 1)
        .equals("entries.0.message", "Last");

    Ok(())
}

fn with_mailpit() -> Application {
    app::testing::configure()
        .with_envs([
            ("DEV_TOOLBAR_IN_TESTS", "true"),
            ("MAIL_MAILER", "mailpit"),
            ("DDEV_PRIMARY_URL", "https://omnia.ddev.site"),
        ])
        .create()
}

#[laravel::test(app = with_mailpit)]
async fn the_toolbar_links_to_mailpit_when_it_receives_the_emails(app: Application) -> laravel::Result<()> {
    app.get("/setup")
        .await
        .assert_inertia()
        .equals("devToolbar.mailpitUrl", "https://omnia.ddev.site:8026/");

    Ok(())
}

#[laravel::test(app = app::testing::local)]
async fn the_toolbar_has_no_link_to_mailpit_with_another_mailer(app: Application) -> laravel::Result<()> {
    app.get("/setup")
        .await
        .assert_inertia()
        .equals("devToolbar.mailpitUrl", json!(null));

    Ok(())
}
