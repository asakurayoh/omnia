//! These tests commit what they write, since the development tools need the `local` environment.

use std::fs;
use std::sync::{Arc, Mutex};

use app::actions::item_types::shared_fields;
use app::actions::memberships::{self, invitations, manager_requests};
use app::actions::{developer, item_types, visits};
use app::models::{Field, Installation, JournalEntry, Role, Space, User};
use app::support::field_kinds;
use app::support::locale::Locale;
use app::support::logs::{Level, latest};
use app::testing::{configure_committing, create_local, install, journal_entries, rebuild_database};
use laravel::config::database::Endpoint;
use laravel::config::logging::{Destination, LogFormat};
use laravel::http::{Method, client};
use laravel::mail;
use laravel::model::create;
use laravel::storage;
use serde_json::Value;
use tenancy::testing::prelude::*;

fn local(database: &'static str) -> Application {
    configure_committing(database).with_env("APP_ENV", "local").create()
}

/// Every route of the development tools, with its method.
async fn tools(app: &Application) -> laravel::Result<Vec<(Method, String)>> {
    let list = app.command("route:list --json").await;
    let routes: Vec<Value> = serde_json::from_str(list.output())?;

    Ok(routes
        .iter()
        .filter_map(|route| Some((route["methods"][0].as_str()?, route["uri"].as_str()?)))
        .filter(|(_, uri)| uri.starts_with("/_dev"))
        .map(|(method, uri)| (method.parse().unwrap(), uri.replace("/{page?}", "")))
        .collect())
}

#[laravel::test]
async fn nothing_exists_outside_local(app: Application) -> laravel::Result<()> {
    // Should this test ever fail, it must not delete real files...
    let _disks = (storage::fake("local")?, storage::fake("public")?);
    let ann = install(Locale::En).await?;
    let tools = tools(&create_local()).await?;
    assert!(tools.len() >= 8, "{tools:?}");

    for (method, path) in tools {
        app.request(method, &path).acting_as(&ann).await.assert_not_found();
    }
    app.get("/")
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_dont_see_html(r#"id="developer-toolbar""#);

    Ok(())
}

#[laravel::test]
async fn every_page_has_the_toolbar() -> laravel::Result<()> {
    let app = local("test_toolbar_pages");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;

        app.get("/login").await.assert_see_html(r#"id="developer-toolbar""#);
        app.get("/")
            .acting_as(&ann)
            .await
            .assert_see_html(r#"id="developer-toolbar""#);
        app.get("/unknown/page")
            .acting_as(&ann)
            .await
            .assert_not_found()
            .assert_see_html(r#"id="developer-toolbar""#);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_status_tells_the_user_the_space_and_the_role() -> laravel::Result<()> {
    let app = local("test_toolbar_status");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let family = create!(Space::factory() { address: "famille", name: "Famille" }).await?;
        let sam = create!(User::factory() { name: "Sam" }).await?;
        memberships::add(&sam, &family, Role::Manager).await?;

        let status: Value = app
            .get("/_dev/toolbar?path=/famille/membres")
            .acting_as(&sam)
            .await
            .assert_ok()
            .json();
        assert_eq!(status["user"], json!({ "name": "Sam", "superadmin": false }));
        assert_eq!(
            (&status["space"], &status["role"]),
            (&json!("Famille"), &json!("manager"))
        );
        assert_eq!(status["users"].as_array().unwrap().len(), 2);
        assert_eq!(
            status["spaces"],
            json!([{
                "id": family.id,
                "name": "Famille",
                "address": "famille",
                "state": "open",
                "beingDeleted": false,
            }])
        );

        let status: Value = app.get("/_dev/toolbar?path=/login").await.assert_ok().json();
        assert_eq!((&status["user"], &status["space"]), (&Value::Null, &Value::Null));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn one_can_sign_in_as_anyone() -> laravel::Result<()> {
    let app = local("test_toolbar_sign_in");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let sam = User::factory().create().await?;

        app.post("/_dev/session")
            .acting_as(&ann)
            .json(json!({ "user_id": sam.id }))
            .await
            .assert_status(204)
            .assert_authenticated_as(&sam);

        // The code that this browser waited for no longer matters...
        let _mail = mail::fake();
        let browser = app.post("/login").form([("email", "lou@example.com")]).await;
        let signed_in = app
            .post("/_dev/session")
            .with_cookies_from(&browser)
            .json(json!({ "user_id": sam.id }))
            .await;
        let status: Value = app.get("/_dev/toolbar").with_cookies_from(&signed_in).await.json();
        assert_eq!(status["waitsForCode"], json!(false));
        app.post("/_dev/session")
            .json(json!({ "user_id": 99 }))
            .await
            .assert_not_found();

        Ok(())
    })
    .await
}

#[laravel::test]
async fn one_can_change_their_own_role() -> laravel::Result<()> {
    let app = local("test_toolbar_role");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let family = create!(Space::factory() { address: "famille" }).await?;
        let club = create!(Space::factory() { address: "club" }).await?;
        let (sam, lou) = (User::factory().create().await?, User::factory().create().await?);
        for (user, space) in [(&sam, &family), (&sam, &club), (&lou, &family)] {
            memberships::add(user, space, Role::Manager).await?;
        }
        let change = async |user: &User, address: &str| {
            app.put("/_dev/role")
                .acting_as(user)
                .json(json!({ "address": address, "role": "reader" }))
                .await
        };

        change(&sam, "famille").await.assert_status(204);
        change(&ann, "famille").await.assert_not_found();
        change(&sam, "unknown").await.assert_not_found();

        assert_eq!(memberships::role(&sam, &family).await?, Some(Role::Reader));
        assert_eq!(memberships::role(&sam, &club).await?, Some(Role::Manager));
        assert_eq!(memberships::role(&lou, &family).await?, Some(Role::Manager));
        assert_eq!(memberships::role(&ann, &family).await?, None);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_code_shown_signs_in() -> laravel::Result<()> {
    let app = local("test_toolbar_code");

    app.scope(async || {
        rebuild_database(&app).await;
        let _mail = mail::fake();
        install(Locale::En).await?;
        let sam = create!(User::factory() { email: "sam@example.com" }).await?;
        app.post("/_dev/sign-in-code").await.assert_not_found();

        let browser = app.post("/login").form([("email", "sam@example.com")]).await;
        let status: Value = app.get("/_dev/toolbar").with_cookies_from(&browser).await.json();
        assert_eq!(status["waitsForCode"], json!(true));
        let shown: Value = app
            .post("/_dev/sign-in-code")
            .with_cookies_from(&browser)
            .await
            .assert_ok()
            .json();
        app.post("/login/code")
            .with_cookies_from(&browser)
            .form([("code", shown["code"].as_str().unwrap())])
            .await
            .assert_authenticated_as(&sam);

        // An address without an account has no code that works...
        let browser = app.post("/login").form([("email", "nobody@example.com")]).await;
        let shown: Value = app
            .post("/_dev/sign-in-code")
            .with_cookies_from(&browser)
            .await
            .assert_ok()
            .json();
        assert_eq!(shown["code"], Value::Null);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_demo_data_replaces_everything() -> laravel::Result<()> {
    let app = local("test_toolbar_demo");

    app.scope(async || {
        rebuild_database(&app).await;
        let (private, public) = (storage::fake("local")?, storage::fake("public")?);
        let ann = install(Locale::En).await?;
        let old = create!(Space::factory() { address: "ancien" }).await?;
        old.run(async { create!(JournalEntry { action: "invited" }).await })
            .await?;
        private.put("spaces/photo.jpg", "photo").await?;
        public.put("photo.jpg", "photo").await?;

        // Twice, since it starts from any state...
        for _ in 0..2 {
            app.post("/_dev/demo-data")
                .acting_as(&ann)
                .await
                .assert_status(204)
                .assert_guest();
        }

        assert!(!private.exists("spaces/photo.jpg").await? && !public.exists("photo.jpg").await?);
        assert!(Installation::current().await?.is_installed());
        assert_eq!(User::query().count().await?, 4);
        let addresses = Space::query().order_by(Space::address).pluck(Space::address).await?;
        assert_eq!(addresses, ["club", "famille"]);
        assert_eq!(old.run(async { JournalEntry::query().count().await }).await?, 0);

        let family = Space::query()
            .filter(Space::address.eq("famille"))
            .first_or_fail()
            .await?;
        let club = Space::query().filter(Space::address.eq("club")).first_or_fail().await?;
        let mut roles = Vec::new();
        for email in ["sam@example.com", "lou@example.com", "kim@example.com"] {
            let user = User::find_by_email(email).await?.unwrap();
            roles.push((
                memberships::role(&user, &family).await?,
                memberships::role(&user, &club).await?,
            ));
        }
        assert_eq!(
            roles,
            [
                (Some(Role::Manager), Some(Role::Reader)),
                (Some(Role::Member), None),
                (Some(Role::Manager), Some(Role::Manager)),
            ]
        );
        let waiting: Vec<_> = invitations::waiting(&family)
            .await?
            .into_iter()
            .map(|invitation| (invitation.is_expired(), invitation.email))
            .collect();
        assert_eq!(
            waiting,
            [
                (false, "alex@example.com".to_owned()),
                (true, "max@example.com".to_owned())
            ]
        );

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_command_gives_the_same_journal_as_the_button() -> laravel::Result<()> {
    let errors = Arc::new(Mutex::new(Vec::new()));
    let reported = Arc::clone(&errors);
    let app = configure_committing("test_toolbar_seed")
        .with_env("APP_ENV", "local")
        .with_errors(move |handler, _| {
            let reported = Arc::clone(&reported);
            handler.report_all(move |error| reported.lock().unwrap().push(error.to_string()));
        })
        .create();

    app.scope(async || {
        let _disks = (storage::fake("local")?, storage::fake("public")?);
        let journal = async || -> laravel::Result<Vec<_>> {
            let family = Space::query()
                .filter(Space::address.eq("famille"))
                .first_or_fail()
                .await?;

            Ok(journal_entries(&family)
                .await?
                .into_iter()
                .map(|entry| (entry.user_name, entry.action, entry.details, entry.during_visit))
                .collect())
        };

        app.command("migrate:fresh --seed --force --database postgres")
            .await
            .assert_successful();
        assert_eq!(*errors.lock().unwrap(), Vec::<String>::new());
        let from_command = journal().await?;

        app.post("/_dev/demo-data").await.assert_status(204);

        assert!(!from_command.is_empty());
        assert_eq!(from_command, journal().await?);
        for space in Space::query().get().await? {
            assert!(item_types::all(&space).await?.len() > 1, "{} has no types", space.name);
        }
        let famille = Space::query()
            .filter(Space::address.eq("famille"))
            .first_or_fail()
            .await?;
        let kinds = famille.run(async { Field::query().pluck(Field::kind).await }).await?;
        for kind in field_kinds::all() {
            assert!(kinds.contains(&kind.value), "no field is a {:?}", kind.value);
        }
        let shared = shared_fields::all(&famille).await?;
        assert_eq!(shared.len(), 1);
        let required: Vec<_> = shared[0].places.iter().map(|place| place.required).collect();
        assert!(required.len() == 2 && required[0] != required[1], "{required:?}");

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_reset_leads_back_to_the_setup() -> laravel::Result<()> {
    let app = local("test_toolbar_reset");

    app.scope(async || {
        rebuild_database(&app).await;
        let _disks = (storage::fake("local")?, storage::fake("public")?);
        developer::use_demo_data().await?;

        app.delete("/_dev/database").await.assert_status(204);

        assert_eq!(User::query().count().await?, 0);
        assert_eq!(Space::query().count().await?, 0);
        app.get("/").await.assert_redirect_to("/setup");
        app.command("setup:token").await.assert_successful();

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_30_days_of_a_space_being_deleted_can_pass() -> laravel::Result<()> {
    let app = local("test_toolbar_erasure");

    app.scope(async || {
        rebuild_database(&app).await;
        let _disks = (storage::fake("local")?, storage::fake("public")?);
        install(Locale::En).await?;
        let family = Space::factory().create().await?;
        let club = Space::factory().being_deleted().create().await?;
        let erase = async |space: &Space| {
            app.post("/_dev/space-erasure")
                .json(json!({ "space_id": space.id }))
                .await
        };

        erase(&family).await.assert_not_found();
        erase(&club).await.assert_status(204);

        assert_eq!(Space::query().pluck(Space::id).await?, [family.id]);

        Ok(())
    })
    .await
}

fn line(time: &str, level: &str, message: &str, path: &str) -> String {
    json!({ "time": time, "level": level, "message": message, "target": "app", "request": { "path": path } })
        .to_string()
}

#[test]
fn the_logs_show_the_latest_entries_first_and_can_be_filtered() {
    let directory = std::env::temp_dir().join("omnia-test-logs");
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir(&directory).unwrap();
    let write = |name: &str, lines: &[String]| fs::write(directory.join(name), lines.join("\n")).unwrap();
    let many: Vec<_> = (0..150).map(|n| line("1", "info", &format!("old {n}"), "/")).collect();
    write("laravel.2026-12-30.log", &many);
    write(
        "laravel.2026-12-31.log",
        &[
            line("2", "warning", "Slow page", "/famille"),
            "not JSON".to_owned(),
            line("3", "error", "Broken page", "/club"),
            line("4", "info", "Toolbar", "/_dev/toolbar"),
            line("5", "error", "Broken toolbar", "/_dev/demo-data"),
        ],
    );
    let messages = |level, search| -> Vec<String> {
        let entries = latest(&directory, level, search).unwrap();
        entries.into_iter().map(|entry| entry.message).collect()
    };

    let all = messages(Level::Trace, "");
    assert_eq!(all.len(), 100);
    assert_eq!(all[..3], ["Broken toolbar", "Broken page", "Slow page"]);
    assert_eq!(
        messages(Level::Warning, ""),
        ["Broken toolbar", "Broken page", "Slow page"]
    );
    assert!(messages(Level::Trace, "level").is_empty());
    assert_eq!(messages(Level::Trace, "FAMILLE"), ["Slow page"]);
    let _ = fs::remove_dir_all(&directory);
}

#[laravel::test(app = create_local)]
async fn an_unknown_level_shows_the_default(app: Application) {
    app.get("/_dev/logs?level=loud").await.assert_ok();
}

#[laravel::test]
async fn only_local_keeps_the_logs_in_files(app: Application) {
    let keeps_files = |app: &Application| {
        app.config()
            .logging
            .channels
            .iter()
            .any(|channel| channel.destination == Destination::Daily && channel.format == Some(LogFormat::Json))
    };

    assert!(keeps_files(&create_local()) && !keeps_files(&app));
}

#[laravel::test]
async fn a_database_that_writes_elsewhere_is_never_erased() -> laravel::Result<()> {
    let app = configure_committing("test_toolbar_elsewhere")
        .with_env("APP_ENV", "local")
        .with_config(|config, _| {
            let connection = config.database.connections.get_mut("postgres").unwrap();
            connection.write = Some(Endpoint::new("postgres://db.example.com/omnia"));
        })
        .create();

    app.scope(async || {
        assert_eq!(developer::local_database(), None);
        assert!(developer::start_over().await.is_err());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_setup_token_can_be_shown_and_replaced_until_the_setup_is_done() -> laravel::Result<()> {
    let app = local("test_toolbar_setup_token");

    app.scope(async || {
        rebuild_database(&app).await;
        let status: Value = app.get("/_dev/toolbar").await.json();
        assert_eq!(status["installed"], json!(false));

        let first: Value = app.post("/_dev/setup-token").await.assert_ok().json();
        let same: Value = app.post("/_dev/setup-token").await.json();
        let replaced: Value = app.put("/_dev/setup-token").await.assert_ok().json();
        assert_eq!(first, same);
        assert_ne!(first, replaced);

        let form = |token: &Value| {
            [
                ("token", token["token"].as_str().unwrap().to_owned()),
                ("language", "fr".to_owned()),
                ("name", "Ann".to_owned()),
                ("email", "ann@example.com".to_owned()),
            ]
        };
        app.post("/setup").form(form(&first)).await.assert_invalid(&["token"]);
        app.post("/setup").form(form(&replaced)).await.assert_redirect_to("/");

        app.post("/_dev/setup-token").await.assert_not_found();
        app.put("/_dev/setup-token").await.assert_not_found();

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_latest_link_received_can_be_opened() -> laravel::Result<()> {
    let app = configure_committing("test_toolbar_link")
        .with_envs([
            ("APP_ENV", "local"),
            ("APP_URL", "https://omnia.test"),
            ("MAILPIT_URL", "http://mailpit.test:8025"),
        ])
        .create();

    app.scope(async || {
        rebuild_database(&app).await;
        let html = |url: &str| json!({ "HTML": format!("<p>Hello</p><a href=\"{url}\">Open</a>") });
        let http = client::fake()
            .with(
                "mailpit.test:8025/api/v1/messages*",
                json!({ "messages": [{ "ID": "code" }, { "ID": "elsewhere" }, { "ID": "new" }, { "ID": "old" }] }),
            )
            .with("mailpit.test:8025/api/v1/message/code", html("https://omnia.test"))
            .with(
                "mailpit.test:8025/api/v1/message/elsewhere",
                html("https://example.com/?token=abc"),
            )
            .with(
                "mailpit.test:8025/api/v1/message/new",
                html("https://omnia.test/invitation?token=abc123"),
            );

        let found: Value = app.get("/_dev/email-link").await.assert_ok().json();

        assert_eq!(found["url"], "https://omnia.test/invitation?token=abc123");
        assert_eq!(http.sent().len(), 4);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_latest_invitation_can_expire() -> laravel::Result<()> {
    let app = local("test_toolbar_invitation");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let family = Space::factory().create().await?;
        let _mail = mail::fake();
        for email in ["kim@example.com", "lou@example.com"] {
            invitations::invite(&ann, &family, email, Role::Reader).await?.unwrap();
        }
        let expire = async || -> Value { app.delete("/_dev/invitation").await.assert_ok().json() };

        assert_eq!(expire().await["email"], "lou@example.com");
        assert_eq!(expire().await["email"], "kim@example.com");
        assert_eq!(expire().await["email"], Value::Null);
        let waiting = invitations::waiting(&family).await?;
        assert!(waiting.len() == 2 && waiting.iter().all(|invitation| invitation.is_expired()));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_7_days_of_the_latest_request_about_a_manager_can_pass() -> laravel::Result<()> {
    let app = local("test_toolbar_manager_request");

    app.scope(async || {
        rebuild_database(&app).await;
        let _disks = (storage::fake("local")?, storage::fake("public")?);
        developer::use_demo_data().await?;
        let expire = async || -> Value { app.delete("/_dev/manager-request").await.assert_ok().json() };

        assert_eq!(expire().await["name"], "Kim Tran");
        assert_eq!(expire().await["name"], Value::Null);
        let family = Space::query()
            .filter(Space::address.eq("famille"))
            .first_or_fail()
            .await?;
        assert!(manager_requests::waiting(&family).await?[0].waits_for_superadmin());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn the_hour_of_a_visit_can_pass() -> laravel::Result<()> {
    let app = local("test_toolbar_visit");

    app.scope(async || {
        rebuild_database(&app).await;
        let ann = install(Locale::En).await?;
        let family = create!(Space::factory() { address: "famille" }).await?;
        visits::enter(&ann, &family).await?;
        let status = async || -> Value {
            app.get("/_dev/toolbar?path=/famille")
                .acting_as(&ann)
                .await
                .assert_ok()
                .json()
        };
        let before = status().await;
        assert_eq!((&before["role"], &before["visiting"]), (&Value::Null, &json!(true)));

        app.delete("/_dev/visit").acting_as(&ann).await.assert_no_content();

        assert_eq!(status().await["visiting"], json!(false));
        app.get("/famille").acting_as(&ann).await.assert_forbidden();

        Ok(())
    })
    .await
}
