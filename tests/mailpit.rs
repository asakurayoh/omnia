use app::mail::LoginCode;
use app::models::Locale;
use laravel::http::client;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::json;

const SEND_URL: &str = "http://127.0.0.1:8025/api/v1/send";

#[laravel::test]
async fn the_mailpit_mailer_hands_email_to_mailpit(_app: Application) -> laravel::Result<()> {
    let subject = format!("Your {} sign-in code", laravel::config().app.name);
    let mailpit = client::fake().with(SEND_URL, client::response().json(json!({ "ID": "abc123" })));

    mail::mailer("mailpit")
        .to("ada@example.com")
        .send(LoginCode::new("ABC123", Locale::En))
        .await?;

    mailpit.assert_sent(|request| {
        let email = request.data();

        request.url() == SEND_URL
            && email["To"][0]["Email"] == "ada@example.com"
            && email["Subject"] == subject.as_str()
            && email["Text"].as_str().is_some_and(|text| text.contains("ABC123"))
            && email["HTML"].as_str().is_some_and(|html| html.contains("ABC123"))
    });

    Ok(())
}
