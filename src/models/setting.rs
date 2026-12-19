use laravel::crypt::Encrypted;
use laravel::model::{create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::support::codes;

/// The application's language, chosen at setup. Pages and emails all use it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    #[default]
    En,
    Fr,
}

/// Application-wide settings, kept in a single row.
#[model]
pub struct Setting {
    pub id: i64,
    #[default]
    pub locale: Locale,
    #[serde(skip)]
    pub setup_token: Option<Encrypted<String>>,
    pub google_client_id: Option<String>,
    #[serde(skip)]
    pub google_client_secret: Option<Encrypted<String>>,
    pub google_domain: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Setting {
    const ROW: i64 = 1;

    /// The settings row, created with its defaults the first time it's needed.
    pub async fn current() -> laravel::Result<Self> {
        Self::first_or_create(Self::id.eq(Self::ROW), create!(Self { .. })).await
    }

    /// Whether an administrator has entered a Google OAuth client.
    pub fn has_google(&self) -> bool {
        self.google_client_id.as_deref().is_some_and(|id| !id.is_empty())
            && self
                .google_client_secret
                .as_deref()
                .is_some_and(|secret| !secret.is_empty())
    }

    /// Whether `token` is the setup token. Never true before a token was generated.
    pub fn accepts_setup_token(&self, token: &str) -> bool {
        self.setup_token
            .as_deref()
            .is_some_and(|expected| !expected.is_empty() && *expected == codes::normalize(token))
    }
}
