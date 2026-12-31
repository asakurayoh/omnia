use laravel::queue::{Queueable, job};
use laravel::str::Ulid;
use tenancy::queue::TenantAware;

use crate::actions::email_changes;

/// Send the link that undoes a change of address. A new try replaces the link.
#[derive(Queueable)]
pub struct SendUndoLink {
    pub change_id: Ulid,
}

#[job(tries = 3, backoff = [5.seconds(), 20.seconds()])]
impl SendUndoLink {
    fn middleware(&self) -> TenantAware {
        TenantAware
    }

    async fn handle(self) -> laravel::Result<()> {
        email_changes::send_undo_link(self.change_id).await
    }
}
