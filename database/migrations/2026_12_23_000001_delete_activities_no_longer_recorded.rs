use laravel::db::{self, Transaction};

/// The dev toolbar, setup and visitors are no longer in the activity log: their entries go, for good.
pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        "DELETE FROM activity_log
         WHERE causer_type IN ('dev_toolbar', 'setup', 'visitor')
             OR (log_name = 'security' AND (
                 event IN ('setup_completed', 'setup_token_generated', 'activity_log_cleared', 'sign_in_refused')
                 OR (event = 'signed_in' AND properties ->> 'method' = 'dev_toolbar')
             ))"
    )
    .delete()
    .await?;

    Ok(())
}
