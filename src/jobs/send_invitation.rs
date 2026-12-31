use laravel::queue::{Queueable, job};
use laravel::str::Ulid;
use tenancy::queue::TenantAware;

use crate::actions::memberships::invitations;

/// Send the link of an invitation. It is created here, so that it is never in this job. A new try replaces it.
#[derive(Queueable)]
pub struct SendInvitation {
    pub invitation_id: Ulid,
}

#[job(tries = 3, backoff = [5.seconds(), 20.seconds()])]
impl SendInvitation {
    fn middleware(&self) -> TenantAware {
        TenantAware
    }

    async fn handle(self) -> laravel::Result<()> {
        invitations::send(self.invitation_id).await
    }
}
