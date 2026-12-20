use laravel::console::{Console, command};
use laravel::validation::{Validate, ValidationError};

use crate::actions::activity_log;
use crate::actions::email_changes::{self, Unchanged};
use crate::models::Author;

#[derive(Validate)]
struct NewEmail {
    #[validate(required, email, max_length(255))]
    email: String,
}

/// Give an account another email address, for an owner who lost their inbox or Google account.
#[command("user:email")]
pub async fn user_email(
    /// The address the account uses now.
    current: String,
    /// The address to give it.
    new: String,
    /// Skip the confirmation, for scripts.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let current = current.trim().to_lowercase();
    let new = new.trim().to_lowercase();

    match (NewEmail { email: new.clone() }).validate().await {
        Ok(()) => {}
        Err(ValidationError::Invalid(_)) => {
            console.error(format!("\"{new}\" is not a valid email address."));
            console.error("Nothing was changed.");

            return Ok(1);
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    let user = match email_changes::check_replacement(&current, &new).await? {
        Ok(user) => user,
        Err(unchanged) => return Ok(refuse(console, unchanged, &current, &new)),
    };

    if !force {
        console.warn(format!(
            "{} will sign in with {new} instead of {current}. This signs them out everywhere and unlinks their \
             Google account, if any.",
            user.name
        ));

        if !console
            .confirm(format!("Change the email of {}?", user.name))
            .default(false)
            .await?
        {
            console.error("Nothing was changed.");

            return Ok(1);
        }
    }

    match activity_log::as_author(Author::Console, email_changes::replace(&current, &new)).await? {
        Ok(user) => {
            console.success(format!("{} now signs in with {new}.", user.name));

            Ok(0)
        }
        Err(unchanged) => Ok(refuse(console, unchanged, &current, &new)),
    }
}

/// Say why nothing changed, and return the exit status.
fn refuse(console: &mut Console, unchanged: Unchanged, current: &str, new: &str) -> u8 {
    match unchanged {
        Unchanged::Same => {
            console.info(format!("The account already uses {new}."));

            return 0;
        }
        Unchanged::UnknownUser => console.error(format!("No account uses {current}.")),
        Unchanged::Taken => console.error(format!("Another account already uses {new}.")),
    }

    console.error("Nothing was changed.");

    1
}
