//! Refused sign-ins: a line each in the server's logs, within a limit, and nothing in the activity log.

use std::future::Future;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use app::actions::security_log::{self, Method, Reason};
use app::models::{LogName, User};
use app::testing::{last_login_code, login_form, with_google};
use laravel::auth::social::{self, Provider};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use spatie_activitylog::Activity;
use tracing::instrument::WithSubscriber;

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The refusals that `future` writes in the server's logs, after checking that none is in the activity log.
async fn refusals<F: Future<Output = laravel::Result<()>>>(future: F) -> laravel::Result<Vec<String>> {
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    future.with_subscriber(subscriber).await?;

    let security = Activity::query().filter(Activity::log_name.eq(LogName::Security.as_str()));
    assert!(
        !security.exists().await?,
        "a refusal is not an entry of the activity log"
    );

    let logged = String::from_utf8(lines.0.lock().unwrap().clone()).expect("UTF-8 logs");
    Ok(logged
        .lines()
        .filter(|line| line.contains("Sign-in refused"))
        .map(str::to_owned)
        .collect())
}

/// Whether the line is a warning with each of `parts`.
fn assert_warns(line: &str, parts: &[&str]) {
    assert!(line.contains("WARN"), "{line}");
    for part in parts {
        assert!(line.contains(part), "{part} is missing from: {line}");
    }
}

#[laravel::test]
async fn a_wrong_code_is_in_the_servers_logs_without_the_code(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com" }).await?;
    let mail = mail::fake();
    let response = app
        .post("/login/code")
        .form(&login_form(&app, "ada@example.com").await)
        .await;

    let logged = refusals(async {
        app.post("/login")
            .with_cookies_from(&response)
            .form([("code", "WRONG1")])
            .await
            .assert_invalid(&["code"]);

        Ok(())
    })
    .await?;

    assert_eq!(logged.len(), 1);
    assert_warns(
        &logged[0],
        &["ada@example.com", "method=Code", "reason=CodeInvalid", "ip=127.0.0.1"],
    );
    assert!(!logged[0].contains("WRONG1"));
    assert!(!logged[0].contains(&last_login_code(&mail)));

    Ok(())
}

#[laravel::test]
async fn codes_tried_after_the_lockout_are_not_logged(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com" }).await?;
    let _mail = mail::fake();
    let response = app
        .post("/login/code")
        .form(&login_form(&app, "ada@example.com").await)
        .await;

    let logged = refusals(async {
        for _ in 0..7 {
            app.post("/login")
                .with_cookies_from(&response)
                .form([("code", "WRONG1")])
                .await
                .assert_invalid(&["code"]);
        }

        Ok(())
    })
    .await?;

    assert_eq!(logged.len(), 5);

    Ok(())
}

#[laravel::test]
async fn refused_google_accounts_are_in_the_servers_logs(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com" }).await?;

    for (domain, email, reason) in [
        (None, "stranger@example.com", "reason=GoogleUnknown"),
        (Some("example.com"), "ada@example.com", "reason=GoogleDomain"),
    ] {
        with_google(domain).await?;
        let _social = social::fake().with(Provider::GOOGLE, social::User::fake("google-123").verified_email(email));

        let logged = refusals(async {
            app.get("/auth/google/callback").await.assert_guest();

            Ok(())
        })
        .await?;

        assert_eq!(logged.len(), 1);
        assert_warns(&logged[0], &[email, "method=Google", reason, "ip=127.0.0.1"]);
    }

    Ok(())
}

#[laravel::test]
async fn each_network_address_gets_at_most_twenty_logged_refusals_an_hour(app: Application) -> laravel::Result<()> {
    let refuse = |ip: &'static str| async move {
        security_log::sign_in_refused(None, Method::Code, Reason::CodeInvalid, ip.parse().unwrap()).await
    };

    let logged = refusals(async {
        for _ in 0..25 {
            refuse("203.0.113.7").await?;
        }
        refuse("203.0.113.8").await
    })
    .await?;
    assert_eq!(logged.len(), 21);

    app.travel(61.minutes());
    assert_eq!(refusals(refuse("203.0.113.7")).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn addresses_of_one_ipv6_network_share_the_limit_of_logged_refusals(_app: Application) -> laravel::Result<()> {
    let refuse = |ip: String| async move {
        security_log::sign_in_refused(None, Method::Code, Reason::CodeInvalid, ip.parse().unwrap()).await
    };

    let logged = refusals(async {
        for host in 1..=25 {
            refuse(format!("2001:db8::{host}")).await?;
        }
        refuse("2001:db8:0:1::1".into()).await
    })
    .await?;

    assert_eq!(logged.len(), 21);
    assert!(logged[1].contains("ip=2001:db8::2"), "the line keeps the exact address");

    Ok(())
}
