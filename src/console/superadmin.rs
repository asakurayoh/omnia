use laravel::console::{Console, command};

use crate::actions::superadmins;

/// Let an account manage the whole installation...
#[command("superadmin:grant")]
async fn grant(
    /// The email address of the account.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let user = superadmins::grant(&email).await?;
    console.success(format!("{} is a superadmin.", user.email));

    Ok(())
}

/// Take the superadmin right away from an account. The last superadmin keeps it...
#[command("superadmin:revoke")]
async fn revoke(
    /// The email address of the account.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let user = superadmins::revoke(&email).await?;
    console.success(format!("{} is no longer a superadmin.", user.email));

    Ok(())
}
