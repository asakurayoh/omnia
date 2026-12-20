use laravel::console::{Console, command};

use crate::actions::{activity_log, setup};
use crate::models::Author;
use crate::support::codes;

/// Show the token that unlocks the setup page, until the first administrator exists.
#[command("setup:token")]
pub async fn setup_token(
    /// Replace the token with a new one, for instance if it leaked.
    #[arg(long)]
    regenerate: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if setup::completed().await? {
        console.error("Setup is already complete.");

        return Ok(1);
    }

    let token = activity_log::as_author(Author::Console, async {
        if regenerate {
            setup::new_token().await.map(Ok)
        } else {
            setup::token().await
        }
    })
    .await?;

    let Ok(token) = token else {
        console.error("The setup token can't be decrypted: APP_KEY changed since it was generated.");
        console.error("Run setup:token --regenerate to replace it.");

        return Ok(1);
    };

    console.line(codes::grouped(&token));
    console.note(
        "Next step",
        format!(
            "Open {}/setup and enter this token to create the administrator.",
            laravel::config().app.url
        ),
    );

    Ok(0)
}
