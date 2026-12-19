use app::models::{Locale, Setting};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_application_starts_in_english(_app: Application) -> laravel::Result<()> {
    let settings = Setting::current().await?;

    assert_eq!(settings.locale, Locale::En);

    Ok(())
}

#[laravel::test]
async fn there_is_a_single_settings_row(app: Application) -> laravel::Result<()> {
    let first = Setting::current().await?;
    let second = Setting::current().await?;

    assert_eq!(first.id, second.id);
    app.assert_database_count("settings", 1).await;

    Ok(())
}

#[laravel::test]
async fn pages_receive_the_application_language(app: Application) -> laravel::Result<()> {
    let mut settings = Setting::current().await?;
    update!(settings { locale: Locale::Fr }).await?;

    app.get("/login").await.assert_inertia().equals("locale", "fr");

    Ok(())
}
