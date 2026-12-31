use laravel::http::client;
use laravel::mail::{self, Attachment, Message};
use laravel::testing::prelude::*;

fn with_mailpit() -> Application {
    app::testing::configure()
        .with_envs([("MAIL_MAILER", "mailpit"), ("MAILPIT_URL", "http://mailpit.test:8025")])
        .create()
}

#[laravel::test(app = with_mailpit)]
async fn mailpit_receives_the_whole_email(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("mailpit.test:8025/*", json!({ "ID": "abc123" }));

    let message = Message::new()
        .from(("club@example.com", "Club"))
        .reply_to("answers@example.com")
        .subject("Hello")
        .html("<p>Hello</p><img src=\"cid:logo\">")
        .text("Hello")
        .header("X-Omnia", "yes")
        .tag("category", "test")
        .attach(Attachment::from_bytes("a,b", "items.csv"))
        .embed("logo", Attachment::from_bytes("png", "logo.png"));
    mail::to(("ann@example.com", "Ann Roy"))
        .cc("bob@example.com")
        .bcc("eve@example.com")
        .send(message)
        .await?;

    let [request] = http.sent().try_into().expect("one request");
    assert_eq!(request.url(), "http://mailpit.test:8025/api/v1/send");
    assert_eq!(
        request.data(),
        json!({
            "From": { "Email": "club@example.com", "Name": "Club" },
            "To": [{ "Email": "ann@example.com", "Name": "Ann Roy" }],
            "Cc": [{ "Email": "bob@example.com", "Name": "" }],
            "Bcc": ["eve@example.com"],
            "ReplyTo": [{ "Email": "answers@example.com", "Name": "" }],
            "Subject": "Hello",
            "HTML": "<p>Hello</p><img src=\"cid:logo\">",
            "Text": "Hello",
            "Headers": { "X-Omnia": "yes" },
            "Tags": ["category test"],
            "Attachments": [
                { "Filename": "items.csv", "ContentType": "text/csv", "ContentID": "", "Content": "YSxi" },
                { "Filename": "logo.png", "ContentType": "image/png", "ContentID": "logo", "Content": "cG5n" },
            ],
        })
    );

    Ok(())
}

#[laravel::test(app = with_mailpit)]
async fn the_error_says_when_mailpit_does_not_answer(_app: Application) {
    let _http = client::fake().with("*", client::failed_connection());

    let error = mail::to("ann@example.com")
        .send(Message::new().subject("Hello").text("Hello"))
        .await
        .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("Mailpit doesn't answer at http://mailpit.test:8025"),
        "{error}"
    );
}

#[laravel::test(app = with_mailpit)]
async fn the_error_says_why_mailpit_refuses_an_email(_app: Application) {
    let _http = client::fake().with(
        "*",
        client::response()
            .status(400)
            .json(json!({ "Error": "invalid To address" })),
    );

    let error = mail::to("ann@example.com")
        .send(Message::new().subject("Hello").text("Hello"))
        .await
        .unwrap_err();

    assert!(error.to_string().contains("invalid To address"), "{error}");
}
