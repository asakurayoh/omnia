use app::mail::TestEmail;
use laravel::http::client;
use laravel::mail;
use laravel::testing::prelude::*;

fn with_mailpit() -> Application {
    app::testing::configure().with_env("MAIL_MAILER", "mailpit").create()
}

#[laravel::test]
async fn the_command_sends_the_test_email_in_the_default_language(app: Application) {
    let mail = mail::fake();

    app.command("mail:test ann@example.com")
        .await
        .assert_successful()
        .assert_error_output_contains("ann@example.com");

    mail.assert_sent_where::<TestEmail>(|sent| {
        sent.has_to("ann@example.com")
            && sent.subject() == "Omnia can send emails"
            && sent.html().is_some_and(|html| html.contains("Hello ann@example.com,"))
            && sent.text().is_some_and(|text| text.contains("Hello ann@example.com,"))
    });
}

#[laravel::test]
async fn the_command_sends_the_test_email_in_french(app: Application) {
    let mail = mail::fake();

    app.command("mail:test ann@example.com --locale fr")
        .await
        .assert_successful();

    mail.assert_sent_where::<TestEmail>(|sent| {
        sent.subject() == "Omnia peut envoyer des courriels"
            && sent
                .html()
                .is_some_and(|html| html.contains("Bonjour ann@example.com,") && html.contains("Tous droits réservés."))
            && sent
                .text()
                .is_some_and(|text| text.contains("Bonjour ann@example.com,"))
    });
}

#[laravel::test]
async fn the_command_refuses_an_unknown_language(app: Application) {
    let mail = mail::fake();

    app.command("mail:test ann@example.com --locale es")
        .await
        .assert_failed();

    mail.assert_nothing_sent();
}

#[laravel::test(app = with_mailpit)]
async fn the_command_fails_when_mailpit_does_not_answer(app: Application) {
    let _http = client::fake().with("*", client::failed_connection());

    app.command("mail:test ann@example.com")
        .await
        .assert_failed()
        .assert_error_output_contains("Mailpit doesn't answer");
}
