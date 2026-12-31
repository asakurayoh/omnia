use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Space, User};
use crate::support::locale::Locale;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    create!(Space {
        address: "famille",
        name: "Famille",
        language: Locale::Fr
    })
    .await?;
    create!(Space {
        address: "club",
        name: "Club",
        language: Locale::En
    })
    .await?;

    Ok(())
}
