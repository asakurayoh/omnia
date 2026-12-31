use std::collections::BTreeMap;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use laravel::http::client::{self, Error};
use laravel::mail::{Address, Attachment, Email, SentMessage, Transport};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::mail::Mailpit;

/// Sends email to Mailpit through its HTTP API, because Laravel has no SMTP transport.
pub struct MailpitTransport {
    pub url: String,
}

#[derive(Deserialize)]
struct Accepted {
    #[serde(rename = "ID")]
    id: String,
}

#[derive(Deserialize)]
struct Received {
    messages: Vec<Summary>,
}

#[derive(Deserialize)]
struct Summary {
    #[serde(rename = "ID")]
    id: String,
}

#[derive(Deserialize)]
struct Content {
    #[serde(rename = "HTML", default)]
    html: String,
}

/// The first link of this site with a token, in the latest emails that Mailpit received.
pub async fn latest_link() -> laravel::Result<Option<String>> {
    let config = laravel::config();
    let api = format!("{}/api/v1", config.section::<Mailpit>().url.trim_end_matches('/'));
    let received: Received = client::get(format!("{api}/messages?limit=20"))
        .ensure_successful()
        .await?
        .json()?;

    for Summary { id } in received.messages {
        let content: Content = client::get(format!("{api}/message/{id}"))
            .ensure_successful()
            .await?
            .json()?;
        if let Some(link) = link_with_token(&content.html, &config.app.url) {
            return Ok(Some(link.to_owned()));
        }
    }

    Ok(None)
}

fn link_with_token<'a>(html: &'a str, site: &str) -> Option<&'a str> {
    html.split("href=\"")
        .skip(1)
        .filter_map(|rest| rest.split_once('"').map(|(link, _)| link))
        .find(|link| link.starts_with(site) && link.contains("?token="))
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
