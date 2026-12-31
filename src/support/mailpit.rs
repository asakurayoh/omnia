use std::collections::BTreeMap;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use laravel::http::client::{self, Error};
use laravel::mail::{Address, Attachment, Email, SentMessage, Transport};
use serde::Deserialize;
use serde_json::{Value, json};

/// Sends email to Mailpit through its HTTP API, because Laravel has no SMTP transport.
pub struct MailpitTransport {
    pub url: String,
}

#[derive(Deserialize)]
struct Accepted {
    #[serde(rename = "ID")]
    id: String,
}

impl Transport for MailpitTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let url = self.url.trim_end_matches('/');

        let response = client::post(format!("{url}/api/v1/send"))
            .json(payload(email).await?)
            .ensure_successful()
            .await
            .map_err(|error| match error {
                Error::Connection(_) => laravel::Error::from(error).context(format!("Mailpit doesn't answer at {url}")),
                error => error.into(),
            })?;
        let accepted: Accepted = response.json()?;

        Ok(SentMessage::new(accepted.id))
    }
}

async fn payload(email: &Email) -> laravel::Result<Value> {
    let mut attachments = Vec::new();
    for file in email.attachments() {
        attachments.push(attachment(file).await?);
    }

    Ok(json!({
        "From": address(email.from()),
        "To": addresses(email.to()),
        "Cc": addresses(email.cc()),
        "Bcc": email.bcc().iter().map(Address::email).collect::<Vec<_>>(),
        "ReplyTo": addresses(email.reply_to()),
        "Subject": email.subject(),
        "HTML": email.html().unwrap_or_default(),
        "Text": email.text().unwrap_or_default(),
        "Headers": email.headers().iter().cloned().collect::<BTreeMap<_, _>>(),
        "Tags": email.tags().iter().map(|(name, value)| format!("{name} {value}")).collect::<Vec<_>>(),
        "Attachments": attachments,
    }))
}

fn addresses(addresses: &[Address]) -> Vec<Value> {
    addresses.iter().map(address).collect()
}

fn address(address: &Address) -> Value {
    json!({ "Email": address.email(), "Name": address.name().unwrap_or_default() })
}

async fn attachment(file: &Attachment) -> laravel::Result<Value> {
    Ok(json!({
        "Filename": file.file_name(),
        "ContentType": file.mime_type(),
        "ContentID": file.content_id().unwrap_or_default(),
        "Content": BASE64_STANDARD.encode(file.bytes().await?),
    }))
}
