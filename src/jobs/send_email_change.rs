use laravel::queue::{Queueable, job};
use laravel::str::Ulid;
use tenancy::queue::TenantAware;

use crate::actions::email_changes;
use crate::models::EmailChange;

/// Tell both addresses about a change that someone asked for.
///
/// The link is created here, so that the page takes as long whether the new address has an account or not.
#[derive(Queueable)]
pub struct SendEmailChange {
    pub change_id: Ulid,
}

#[job(tries = 3, backoff = [5.seconds(), 20.seconds()])]
impl SendEmailChange {
    fn middleware(&self) -> TenantAware {
        TenantAware
    }

    async fn handle(self) -> laravel::Result<()> {
        match EmailChange::find(self.change_id).await? {
            Some(change) => email_changes::announce(change).await,
            None => Ok(()),
        }
    }
}
