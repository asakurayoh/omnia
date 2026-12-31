use laravel::console::{Console, command};

use crate::actions::setup;

/// Show the token that the setup page asks for...
#[command("setup:token")]
async fn setup_token(
    /// Make a new token. The previous one stops working.
    #[arg(long)]
    replace: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    console.line(setup::token(replace).await?);

    Ok(())
}
