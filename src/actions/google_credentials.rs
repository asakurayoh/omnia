//! Checks a Google OAuth client before it is saved.
//!
//! Google has no endpoint to validate a client, so this exchanges a made-up authorization code: Google checks the
//! client first and answers `invalid_client` for a wrong one, then refuses the code itself with `invalid_grant`.

use laravel::http::client::{self, Error};
use laravel::prelude::*;
use serde::Deserialize;

use crate::models::Setting;

const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

const CLIENT_ID_SUFFIX: &str = ".apps.googleusercontent.com";

/// Why Google sign-in can't use a client.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    /// A secret or a domain without a client ID.
    MissingClientId,
    /// A client ID without a secret, given or saved.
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

/// Whether Google accepts this OAuth client. A redirect URI missing from the client only logs a warning.
pub async fn verify(client_id: &str, client_secret: &str) -> laravel::Result<Result<(), Rejected>> {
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

fn is_not_found(description: &str) -> bool {
    description.to_ascii_lowercase().contains("not found")
}
