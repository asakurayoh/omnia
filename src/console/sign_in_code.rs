use laravel::console::{Console, command};

use crate::actions::sign_in;

/// Replace the code that a superadmin just asked for in the browser, when emails don't arrive...
#[command("sign-in:code")]
async fn sign_in_code(
    /// The email address that asked for a code.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    console.line(sign_in::rescue(&email).await?);

    Ok(())
}
