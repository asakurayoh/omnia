use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::{Setting, User};
use crate::support::codes;

const TOKEN_LENGTH: usize = 12;

/// Show the token that unlocks the setup page, until the first administrator exists.
#[command("setup:token")]
pub async fn setup_token(
    /// Replace the token with a new one, for instance if it leaked.
    #[arg(long)]
    regenerate: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if User::query().exists().await? {
        console.error("Setup is already complete.");

        return Ok(1);
    }

    let mut settings = Setting::current().await?;

    let token = match settings.setup_token.as_deref() {
        Some(token) if !regenerate => token.to_owned(),
        _ => {
            let token = codes::generate(TOKEN_LENGTH);
            update!(settings { setup_token: &token }).await?;

            token
        }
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
