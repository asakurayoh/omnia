//! Who manages the whole installation. Only commands on the server change it.

use laravel::db;
use laravel::model::update;

use crate::actions::memberships::manager_requests;
use crate::actions::visits::{self, End};
use crate::models::User;

pub async fn grant(email: &str) -> laravel::Result<User> {
    let mut user = account(email).await?;
    update!(user { superadmin: true }).await?;

    Ok(user)
}

/// Take the right away, unless nobody else has it. This also ends their visit of a space, and the requests about
/// managers that they made as a visitor.
pub async fn revoke(email: &str) -> laravel::Result<User> {
    let mut user = account(email).await?;

    let (user, visit) = db::connection("postgres")?
        .transaction(async |_| {
            // Locked, so that two superadmins removed at the same time can't both be the one before last...
            let superadmins = User::query()
                .filter(User::superadmin.eq(true))
                .order_by(User::id)
                .lock_for_update()
                .get()
                .await?;
            if superadmins.iter().all(|superadmin| superadmin.id == user.id) {
                return Err(laravel::Error::msg(format!("{} is the last superadmin", user.email)));
            }

            update!(user { superadmin: false }).await?;

            let visit = visits::take(&user).await?;

            Ok((user, visit))
        })
        .await?;
    if let Some(visit) = visit {
        visits::record_end(&user, &visit, End::RightTakenAway).await?;
    }
    manager_requests::end_of_visitor(&user).await?;

    Ok(user)
}

/// The account that a command names.
pub async fn account(email: &str) -> laravel::Result<User> {
    User::find_by_email(email)
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("No account has the address {email}")))
}
