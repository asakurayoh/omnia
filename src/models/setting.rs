use laravel::auth::policy;
use laravel::config::social::Credentials;
use laravel::crypt::Encrypted;
use laravel::model::{create, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};
use spatie_permission::HasRoles;

use crate::models::{LogName, User, permissions};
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

    const SETUP_TOKEN_LENGTH: usize = 12;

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

    /// The Google OAuth client to sign in with, once an administrator has entered one.
    pub fn google_credentials(&self) -> Option<Credentials> {
        if !self.has_google() {
            return None;
        }

        Some(Credentials {
            client_id: self.google_client_id.clone()?,
            client_secret: self.google_client_secret.as_deref()?.to_string(),
            redirect: Some(Self::google_callback_url()),
        })
    }

    /// Turn Google sign-in off, forgetting the client and the domain.
    pub async fn forget_google(&mut self) -> laravel::Result<()> {
        update!(self {
            google_client_id: None,
            google_client_secret: None,
            google_domain: None,
        })
        .await
    }

    /// Where Google sends people back to; it must be listed in the OAuth client.
    pub fn google_callback_url() -> String {
        format!(
            "{}/auth/google/callback",
            laravel::config().app.url.trim_end_matches('/')
        )
    }

    /// Replace the setup token with a new one, and return it.
    pub async fn regenerate_setup_token(&mut self) -> laravel::Result<String> {
        let token = codes::generate(Self::SETUP_TOKEN_LENGTH);
        update!(self { setup_token: &token }).await?;

        Ok(token)
    }

    /// Whether `token` is the setup token. Never true before a token was generated.
    pub fn accepts_setup_token(&self, token: &str) -> bool {
        self.setup_token
            .as_deref()
            .is_some_and(|expected| !expected.is_empty() && *expected == codes::normalize(token))
    }
}

impl ActivityModel for Setting {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::Settings
            .options()
            .log_only(["locale", "google_client_id", "google_client_secret", "google_domain"])
    }

    // The row is created with its defaults the first time it's read: only changes are worth a line.
    fn events_to_be_recorded(&self) -> Vec<String> {
        vec!["updated".into()]
    }

    // The log says that the Google secret changed, never what it was or became.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        let mut secret_changed = false;
        for side in ["attributes", "old"] {
            if let Some(values) = activity
                .attribute_changes
                .get_mut(side)
                .and_then(|values| values.as_object_mut())
            {
                secret_changed |= values.remove("google_client_secret").is_some();
            }
        }

        if secret_changed {
            activity.properties.insert("google_secret_changed".into(), true.into());
        }

        Ok(())
    }
}

/// Only users allowed to manage settings change them.
pub struct SettingPolicy;

#[policy]
impl SettingPolicy {
    pub async fn update(user: &User) -> laravel::Result<bool> {
        user.has_permission_to(permissions::MANAGE_SETTINGS).await
    }
}
