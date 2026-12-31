use laravel::db::seeder;
use laravel::model::{create, update};

use crate::actions::memberships;
use crate::models::{Installation, Role, Space, User};
use crate::support::locale::Locale;

/// The demo data: an installation ready to use, with two spaces. The developer toolbar uses it too.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let mut installation = Installation::current().await?;
    if !installation.is_installed() {
        update!(installation {
            language: Locale::Fr,
            installed_at: laravel::now(),
            setup_token: None::<String>
        })
        .await?;
    }

    create!(User {
        name: "Ann Roy",
        email: "ann@example.com",
        superadmin: true
    })
    .await?;
    let sam = create!(User {
        name: "Sam Côté",
        email: "sam@example.com"
    })
    .await?;
    let kim = create!(User {
        name: "Kim Tran",
        email: "kim@example.com"
    })
    .await?;
    let lou = create!(User {
        name: "Lou Gagnon",
        email: "lou@example.com"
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

    memberships::add(&sam, &family, Role::Manager).await?;
    memberships::add(&sam, &club, Role::Reader).await?;
    memberships::add(&lou, &family, Role::Member).await?;
    memberships::add(&kim, &club, Role::Manager).await?;

    Ok(())
}
