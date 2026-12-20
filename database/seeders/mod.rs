use laravel::db::seeder;
use laravel::model::create;

use crate::actions::activity_log;
use crate::models::{Author, User};

/// The demo administrator's address.
pub const DEMO_EMAIL: &str = "demo@example.com";

/// Fill the database with the demo data, as the console. Model events stay on: the activity log records through them.
#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    activity_log::as_author(Author::Console, demo_data()).await?;

    Ok(())
}

/// The demo data, which installs the application: for now, an administrator to sign in as. The dev toolbar's
/// shortcut fills the application with it too.
pub async fn demo_data() -> laravel::Result<User> {
    create!(User::factory().admin() {
        name: "Demo User",
        email: DEMO_EMAIL,
    })
    .await
}
