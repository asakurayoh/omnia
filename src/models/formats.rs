use crate::models::{IsbnRanges, Locale, Setting};

/// What the way the application shows a value depends on, besides its property.
#[derive(Clone, Debug)]
pub struct Formats {
    /// Where the hyphens of an ISBN go.
    pub ranges: IsbnRanges,
    /// The language of the dates.
    pub locale: Locale,
}

impl Formats {
    pub async fn current() -> laravel::Result<Self> {
        // The column alone: see `Setting::row`.
        let locale: Vec<Locale> = Setting::row().pluck(Setting::locale).await?;

        Ok(Self {
            ranges: IsbnRanges::current().await?,
            locale: locale.first().copied().unwrap_or_default(),
        })
    }
}
