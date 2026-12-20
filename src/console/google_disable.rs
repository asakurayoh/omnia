use laravel::console::{Console, command};

use crate::actions::activity_log;
use crate::models::{Author, Setting};

/// Turn Google sign-in off, erasing the saved OAuth client and domain.
#[command("google:disable")]
pub async fn google_disable(
    /// Skip the confirmation, for scripts.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let mut settings = Setting::current().await?;

    if settings.google_client_id.is_none()
        && settings.google_client_secret.is_none()
        && settings.google_domain.is_none()
    {
        console.info("Google sign-in is already turned off.");

        return Ok(0);
    }

    if !force {
        console.warn(
            "This erases the Google client ID, client secret and domain. \
             Without working email, nobody can sign in afterwards.",
        );

        if !console.confirm("Turn Google sign-in off?").default(false).await? {
            console.error("Nothing was changed.");

            return Ok(1);
        }
    }

    activity_log::as_author(Author::Console, settings.forget_google()).await?;
    console.success("Google sign-in is turned off.");

    Ok(0)
}
