//! Saves the Google OAuth client, once Google has accepted it, and forgets it.
//!
//! Google has no endpoint to validate a client, so this exchanges a made-up authorization code: Google checks the
//! client first and answers `invalid_client` for a wrong one, then refuses the code itself with `invalid_grant`.

use laravel::db;
use laravel::http::client::{self, Error};
use laravel::model::update;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::actions::activity_log::Entry;
use crate::models::{LogName, Setting};

const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

const CLIENT_ID_SUFFIX: &str = ".apps.googleusercontent.com";

/// Why Google sign-in can't use a client.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    /// A secret or a domain without a client ID.
    MissingClientId,
    /// A client ID without a secret, given or saved, or whose saved secret changed during the check.
    MissingSecret,
    /// The Workspace domain is not a bare domain like `example.com`.
    InvalidDomain,
    /// Not shaped like a Google OAuth client ID.
    MalformedClientId,
    /// Google has no OAuth client with this ID.
    UnknownClient,
    /// Google refused the client secret.
    WrongSecret,
    /// Google didn't answer, or not as expected, so the client couldn't be checked.
    Unreachable,
}

impl Rejected {
    /// The form field the rejection is about.
    pub fn field(&self) -> &'static str {
        match self {
            Self::MissingSecret | Self::WrongSecret => "client_secret",
            Self::InvalidDomain => "domain",
            Self::MissingClientId | Self::MalformedClientId | Self::UnknownClient | Self::Unreachable => "client_id",
        }
    }

    /// The translation key of the message to show.
    pub fn message(&self) -> &'static str {
        match self {
            Self::MissingClientId | Self::MissingSecret => "errors.required",
            Self::InvalidDomain => "errors.domain_invalid",
            Self::MalformedClientId => "errors.google_client_id_format",
            Self::UnknownClient => "errors.google_client_unknown",
            Self::WrongSecret => "errors.google_secret_wrong",
            Self::Unreachable => "errors.google_unreachable",
        }
    }
}

#[derive(Default, Deserialize)]
struct TokenError {
    error: String,
    #[serde(default)]
    error_description: String,
}

/// Check the Google OAuth client, then save it if Google accepts it; nothing is saved otherwise. A `None` or empty
/// secret keeps the saved one, unless it was erased or replaced while Google was asked: Google never checked that pair.
/// An empty client ID turns Google off without asking Google, unless a secret or a domain came with it.
pub async fn configure(
    client_id: &str,
    client_secret: Option<&str>,
    domain: Option<&str>,
) -> laravel::Result<Result<(), Rejected>> {
    let settings = Setting::current().await?;
    let client_secret = client_secret.filter(|secret| !secret.is_empty());

    if client_id.is_empty() {
        if client_secret.is_some() || domain.is_some_and(|domain| !domain.is_empty()) {
            return Ok(Err(Rejected::MissingClientId));
        }

        forget().await?;

        return Ok(Ok(()));
    }

    let Some(checked_secret) = client_secret
        .or(google_secret(&settings))
        .filter(|secret| !secret.is_empty())
    else {
        return Ok(Err(Rejected::MissingSecret));
    };

    if domain.is_some_and(|domain| !is_domain(domain)) {
        return Ok(Err(Rejected::InvalidDomain));
    }

    if let Err(rejected) = verify(client_id, checked_secret).await? {
        return Ok(Err(rejected));
    }

    // Only now: a lock held while Google answers would block every other change of the settings...
    db::transaction(async |_| {
        let mut settings = Setting::row().lock_for_update().first_or_fail().await?;

        if client_secret.is_none() && google_secret(&settings) != Some(checked_secret) {
            return Ok(Err(Rejected::MissingSecret));
        }

        // One write, so that the activity log shows one change...
        let mut update = settings.update().google_client_id(client_id).google_domain(domain);
        if let Some(secret) = client_secret {
            update = update.google_client_secret(secret);
        }
        update.await?;

        Ok(Ok(()))
    })
    .await
}

fn google_secret(settings: &Setting) -> Option<&str> {
    settings.google_client_secret.as_deref().map(String::as_str)
}

/// Turn Google sign-in off, erasing the client ID, its secret and the domain. The secret is never decrypted, so this
/// also works once no key decrypts it, after `APP_KEY` changed. The settings log records it as the `Setting` model
/// records its changes.
pub async fn forget() -> laravel::Result<()> {
    db::transaction(async |_| {
        // Locked, so that the entry shows what is erased, and only once...
        let saved = Setting::lock_saved().await?;

        if !saved.has_google_settings() {
            return Ok(());
        }

        update!(Setting::row() {
            google_client_id: None,
            google_client_secret: None,
            google_domain: None,
        })
        .await?;

        let (mut old, mut attributes) = (Map::new(), Map::new());
        for (column, value) in saved.logged_google_values() {
            if let Some(value) = value {
                old.insert(column.into(), value.into());
                attributes.insert(column.into(), Value::Null);
            }
        }

        let mut properties = Map::new();
        if saved.has_google_secret() {
            Setting::log_secret_changed(&mut properties);
        }

        Entry::new(LogName::Settings, "updated")
            .about_key::<Setting>(Setting::ROW)
            .changes(old, attributes)
            .with(properties.into())
            .record()
            .await
    })
    .await
}

/// Whether Google accepts this OAuth client. A redirect URI missing from the client only logs a warning.
async fn verify(client_id: &str, client_secret: &str) -> laravel::Result<Result<(), Rejected>> {
    if !client_id.ends_with(CLIENT_ID_SUFFIX) || client_id.len() == CLIENT_ID_SUFFIX.len() {
        return Ok(Err(Rejected::MalformedClientId));
    }

    let redirect_uri = Setting::google_callback_url();
    let sent = client::post(TOKEN_URL)
        .form([
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("code", "omnia-credentials-check"),
            ("grant_type", "authorization_code"),
            ("redirect_uri", redirect_uri.as_str()),
        ])
        .timeout(10.seconds())
        .await;

    let response = match sent {
        Ok(response) => response,
        Err(Error::Connection(error)) => {
            tracing::warn!(%error, "Google could not be reached to check the OAuth client");

            return Ok(Err(Rejected::Unreachable));
        }
        Err(error) => return Err(error.into()),
    };

    let answer = response.json::<TokenError>().unwrap_or_default();

    Ok(match answer.error.as_str() {
        "invalid_grant" => Ok(()),
        // Google only compares the redirect URI once it has accepted the client.
        "redirect_uri_mismatch" => {
            tracing::warn!(
                redirect_uri,
                "The redirect URI is not registered in the Google OAuth client, so Google sign-in will fail until it is"
            );

            Ok(())
        }
        "invalid_client" | "unauthorized_client" => Err(if is_not_found(&answer.error_description) {
            Rejected::UnknownClient
        } else {
            Rejected::WrongSecret
        }),
        _ => {
            tracing::warn!(
                status = %response.status(),
                error = answer.error,
                "Google gave an unexpected answer to the OAuth client check"
            );

            Err(Rejected::Unreachable)
        }
    })
}

/// A bare domain like `example.com`, not an address or a URL.
fn is_domain(domain: &str) -> bool {
    domain.contains('.')
        && domain
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-'))
}

fn is_not_found(description: &str) -> bool {
    description.to_ascii_lowercase().contains("not found")
}
