use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::support::locale::Locale;

/// This installation of Omnia. Its table has a single row, which the migration creates.
#[model(connection = "postgres")]
pub struct Installation {
    pub id: i16,
    /// The name of the main site.
    #[default]
    pub name: String,
    #[serde(skip)]
    pub setup_token: Option<Encrypted<String>>,
    /// The language of the main site, chosen during the setup.
    pub language: Option<Locale>,
    /// When the first superadmin was created.
    pub installed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Installation {
    pub const ID: i16 = 1;

    pub async fn current() -> laravel::Result<Self> {
        Self::find_or_fail(Self::ID).await
    }

    /// The language of the main site, and of its emails.
    pub fn main_language(&self) -> Locale {
        self.language.unwrap_or(Locale::En)
    }

    pub fn is_installed(&self) -> bool {
        self.installed_at.is_some()
    }
}
