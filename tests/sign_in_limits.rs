use std::net::Ipv4Addr;

use app::actions::sign_in;
use app::models::SignInRequest;
use app::support::locale::Locale;
use app::testing::{create_committing, install, rebuild_database};
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn ask(app: &Application, email: &str, ip: Ipv4Addr) -> TestResponse {
    app.post("/login").form([("email", email)]).with_ip(ip).await
}

fn ip(last: u8) -> Ipv4Addr {
    Ipv4Addr::new(203, 0, 113, last)
}

/// Both an address with an account and one without: the limits would otherwise tell them apart.
async fn addresses() -> laravel::Result<[String; 2]> {
    Ok([install(Locale::En).await?.email, "unknown@example.com".to_owned()])
}

#[laravel::test]
async fn an_address_gets_one_code_a_minute(app: Application) -> laravel::Result<()> {
    for email in addresses().await? {
        ask(&app, &email, ip(1)).await.assert_redirect_to("/login/code");

        app.travel(59.seconds());
        ask(&app, &email, ip(2))
            .await
            .assert_invalid_messages(&[("email", "in 1 minute")]);

        app.travel(1.seconds());
        ask(&app, &email, ip(2)).await.assert_redirect_to("/login/code");
    }

    Ok(())
}

#[laravel::test]
async fn an_address_gets_five_codes_an_hour(app: Application) -> laravel::Result<()> {
    for email in addresses().await? {
        for last in 1..=5 {
            ask(&app, &email, ip(last)).await.assert_redirect_to("/login/code");
            app.travel(2.minutes());
        }

        // Ten minutes after the first one...
        ask(&app, &email, ip(6))
            .await
            .assert_invalid_messages(&[("email", "in 50 minutes")]);
        app.travel(49.minutes());
        ask(&app, &email, ip(6)).await.assert_invalid(&["email"]);

        app.travel(1.minutes());
        ask(&app, &email, ip(6)).await.assert_redirect_to("/login/code");
        ask(&app, &email, ip(6)).await.assert_invalid(&["email"]);
    }

    Ok(())
}

#[laravel::test]
async fn an_ip_address_asks_for_twenty_codes_an_hour(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    for number in 1..=20 {
        ask(&app, &format!("person{number}@example.com"), ip(1))
            .await
            .assert_redirect_to("/login/code");
    }

    ask(&app, "last@example.com", ip(1)).await.assert_invalid(&["email"]);
    ask(&app, "last@example.com", ip(2))
        .await
        .assert_redirect_to("/login/code");

    app.travel(1.hours());
    ask(&app, "other@example.com", ip(1))
        .await
        .assert_redirect_to("/login/code");

    Ok(())
}

#[laravel::test]
async fn simultaneous_requests_send_one_code() -> laravel::Result<()> {
    let app = create_committing("test_sign_in_limits");

    app.scope(async || {
        rebuild_database(&app).await;
        install(Locale::En).await?;
        let ask = |network| sign_in::request("ann@example.com", network, false);

        let (first, second, third) = task::try_join!(ask("192.0.2.1"), ask("192.0.2.2"), ask("192.0.2.3"))?;

        let accepted = [first.is_ok(), second.is_ok(), third.is_ok()];
        assert_eq!(accepted.iter().filter(|accepted| **accepted).count(), 1);
        assert_eq!(SignInRequest::query().count().await?, 1);

        Ok(())
    })
    .await
}
