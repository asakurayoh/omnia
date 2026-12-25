use laravel::auth::policy;
use laravel::config::social::Credentials;
use laravel::crypt::{self, DecryptError, Encrypted};
use laravel::db::{self, Builder, col};
use laravel::model::{Model, create, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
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
    /// Whether users can connect AI assistants to their collection.
    #[default]
    pub assistants_enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A secret that no key decrypts anymore, because `APP_KEY` changed without the old key in `APP_PREVIOUS_KEYS`.
#[derive(Debug, PartialEq, Eq)]
pub struct Unreadable;

/// The settings row as the database holds it, its secrets still encrypted. Reading it decrypts nothing, so it works
/// whatever the key, where [`Setting::current`] fails on a secret that no key decrypts.
#[derive(db::FromRow)]
pub struct SavedSettings {
    google_client_id: Option<String>,
    google_client_secret: Option<String>,
    google_domain: Option<String>,
    setup_token: Option<String>,
}

impl SavedSettings {
    /// Whether a Google client ID, secret or domain is saved.
    pub fn has_google_settings(&self) -> bool {
        self.google_client_id.is_some() || self.has_google_secret() || self.google_domain.is_some()
    }

    pub fn has_google_secret(&self) -> bool {
        self.google_client_secret.is_some()
    }

    /// The saved value of each of [`Setting::LOGGED_GOOGLE_COLUMNS`].
    pub fn logged_google_values(&self) -> impl Iterator<Item = (&'static str, Option<&str>)> {
        Setting::LOGGED_GOOGLE_COLUMNS
            .into_iter()
            .zip([self.google_client_id.as_deref(), self.google_domain.as_deref()])
    }

    /// The setup token, once one was generated, or `Unreadable` when no key decrypts it.
    pub fn setup_token(&self) -> laravel::Result<Option<Result<String, Unreadable>>> {
        decrypted(self.setup_token.as_deref())
    }

    /// The Google client secret, once one is saved, or `Unreadable` when no key decrypts it.
    pub fn google_secret(&self) -> laravel::Result<Option<Result<String, Unreadable>>> {
        decrypted(self.google_client_secret.as_deref())
    }

    /// Whether a Google OAuth client is saved, whether or not a key decrypts its secret.
    pub fn has_google(&self) -> bool {
        is_google_client(self.google_client_id.as_deref(), self.google_client_secret.as_deref())
    }
}

/// Whether Google sign-in has what it needs. The secret may still be encrypted.
fn is_google_client(id: Option<&str>, secret: Option<&str>) -> bool {
    [id, secret]
        .iter()
        .all(|value| value.is_some_and(|value| !value.is_empty()))
}

fn decrypted(payload: Option<&str>) -> laravel::Result<Option<Result<String, Unreadable>>> {
    let Some(payload) = payload else {
        return Ok(None);
    };

    match crypt::decrypt_string(payload) {
        Ok(secret) => Ok(Some(Ok(secret))),
        Err(error) if error.is::<DecryptError>() => Ok(Some(Err(Unreadable))),
        Err(error) => Err(error),
    }
}

impl Setting {
    pub const ROW: i64 = 1;

    /// The Google columns that the settings log shows, before and after a change. The secret never appears in it.
    pub const LOGGED_GOOGLE_COLUMNS: [&str; 2] = ["google_client_id", "google_domain"];

    const SETUP_TOKEN_LENGTH: usize = 12;

    /// The settings row, created with its defaults the first time it's needed.
    pub async fn current() -> laravel::Result<Self> {
        Self::first_or_create(Self::id.eq(Self::ROW), create!(Self { .. })).await
    }

    /// The settings row as saved, without decrypting its secrets; created the first time, like [`Self::current`].
    pub async fn saved() -> laravel::Result<SavedSettings> {
        Self::create_row().await?;

        Self::saved_row().first_or_fail().await
    }

    /// Like [`Self::saved`], with the row locked until the current transaction ends: for a write that depends on what
    /// it reads.
    pub async fn lock_saved() -> laravel::Result<SavedSettings> {
        Self::create_row().await?;

        Self::saved_row().lock_for_update().first_or_fail().await
    }

    /// The settings row, for a write that must not load it: loading fails on a secret that no key decrypts.
    pub fn row() -> Builder<Self> {
        Self::query().filter(Self::id.eq(Self::ROW))
    }

    /// Whether an administrator has entered a Google OAuth client.
    pub fn has_google(&self) -> bool {
        is_google_client(
            self.google_client_id.as_deref(),
            self.google_client_secret.as_deref().map(String::as_str),
        )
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

    /// Where Google sends people back to; it must be listed in the OAuth client.
    pub fn google_callback_url() -> String {
        format!(
            "{}/auth/google/callback",
            laravel::config().app.url.trim_end_matches('/')
        )
    }

    /// Replace the setup token with a new one, and return it. The old one is never read, so this also replaces one
    /// that no key decrypts anymore.
    pub async fn regenerate_setup_token() -> laravel::Result<String> {
        let token = codes::generate(Self::SETUP_TOKEN_LENGTH);
        Self::create_row().await?;
        update!(Self::row() { setup_token: &token }).await?;

        Ok(token)
    }

    /// Whether `token` is the setup token. Never true before a token was generated.
    pub fn accepts_setup_token(&self, token: &str) -> bool {
        self.setup_token
            .as_deref()
            .is_some_and(|expected| !expected.is_empty() && *expected == codes::normalize(token))
    }

    /// Say in an entry's `properties` that the Google secret changed: the log never holds the secret itself.
    pub fn log_secret_changed(properties: &mut Map<String, Value>) {
        properties.insert("google_secret_changed".into(), true.into());
    }

    /// The columns of [`SavedSettings`], read without the model, which would decrypt them.
    fn saved_row() -> Builder {
        db::table(Self::META.table)
            .select([
                "google_client_id",
                "google_client_secret",
                "google_domain",
                "setup_token",
            ])
            .filter(col("id").eq(Self::ROW))
    }

    /// Create the row with its defaults if it doesn't exist yet, without loading it if it does.
    async fn create_row() -> laravel::Result<()> {
        if !Self::row().exists().await? {
            Self::current().await?;
        }

        Ok(())
    }
}

impl ActivityModel for Setting {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::Settings.options().log_only(
            ["locale", "google_client_secret", "assistants_enabled"]
                .into_iter()
                .chain(Self::LOGGED_GOOGLE_COLUMNS),
        )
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
            Self::log_secret_changed(&mut activity.properties);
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
