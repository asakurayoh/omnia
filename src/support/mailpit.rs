use laravel::http::client;
use laravel::mail::{Address, Email, SentMessage, Transport};
use serde::Deserialize;
use serde_json::{Value, json};

/// Mailpit's send API. DDEV runs Mailpit in the web container, next to the application.
const SEND_URL: &str = "http://127.0.0.1:8025/api/v1/send";

/// Delivers email to Mailpit, which catches everything the development environment sends (`MAIL_MAILER=mailpit`).
/// Attachments are left out: no email of the application has any.
pub struct MailpitTransport;

#[derive(Deserialize)]
struct Accepted {
    #[serde(rename = "ID")]
    id: String,
}

impl Transport for MailpitTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let accepted: Accepted = client::post(SEND_URL)
            .json(json!({
                "From": address(email.from()),
                "To": addresses(email.to()),
                "Cc": addresses(email.cc()),
                "Bcc": email.bcc().iter().map(Address::email).collect::<Vec<_>>(),
                "ReplyTo": addresses(email.reply_to()),
                "Subject": email.subject(),
                "Text": email.text(),
                "HTML": email.html(),
            }))
            .ensure_successful()
            .await?
            .json()?;

        Ok(SentMessage::new(accepted.id))
    }
}

fn address(address: &Address) -> Value {
    json!({ "Email": address.email(), "Name": address.name() })
}

fn addresses(addresses: &[Address]) -> Vec<Value> {
    addresses.iter().map(address).collect()
}
