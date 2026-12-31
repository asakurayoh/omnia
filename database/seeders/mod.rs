use laravel::db::seeder;
use laravel::model::create;

use crate::actions::memberships;
use crate::models::{Role, Space, User};
use crate::support::locale::Locale;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let family = create!(Space {
        address: "famille",
        name: "Famille",
        language: Locale::Fr
    })
    .await?;
    let club = create!(Space {
        address: "club",
        name: "Club",
        language: Locale::En
    })
    .await?;

    memberships::add(&user, &family, Role::Manager).await?;
    memberships::add(&user, &club, Role::Reader).await?;

    Ok(())
}
