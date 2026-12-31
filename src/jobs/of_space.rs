use laravel::queue::{Attempt, IntoMiddleware, Next, middleware};
use tenancy::TenantOperations;
use tenancy::queue::TenantAware;

use crate::models::Space;

/// The middleware of a job of a space: it opens the space, or drops the job when the space is being deleted.
///
/// The job is lost even if the space is restored: one that ran would write in a space that is being erased.
pub fn of_space() -> impl IntoMiddleware {
    (TenantAware, unless_deleted)
}

#[middleware]
async fn unless_deleted(attempt: &Attempt, next: Next) -> laravel::Result<()> {
    if Space::current().await?.is_some_and(|space| space.is_being_deleted()) {
        attempt.delete();
        return Ok(());
    }

    next.run().await
}
