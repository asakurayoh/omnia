//! The language of the application.

use laravel::db;
use laravel::model::update;

use crate::models::{EntityType, Locale, Setting, Titles};

/// Show the application in another language, dates included: those in the titles of entities are stored in words. The
/// locks keep the saves of entities waiting: a title in the former language would stay.
pub async fn change(locale: Locale) -> laravel::Result<()> {
    db::transaction(async move |_| {
        EntityType::lock_all().await?;
        let mut settings = Setting::current().await?;
        update!(settings { locale }).await?;

        let titles = Titles::read().await?;
        titles.refresh_types(&titles.showing_dates()).await
    })
    .await
}
