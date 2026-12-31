use laravel::console::{Console, command};
use laravel::mail;

use crate::mail::TestEmail;
use crate::support::locale::Locale;

/// Send the test email at once, without the queue...
#[command("mail:test")]
async fn mail_test(
    /// The address to send it to.
    email: String,
    /// The language to write it in.
    #[arg(long, value_enum, default_value_t)]
    locale: Locale,
    console: &mut Console,
) -> laravel::Result<()> {
    mail::to(&email)
        .locale(locale.code())
        .send(TestEmail::new(&email))
        .await?;

    console.success(format!("Sent the test email to {email}."));

    Ok(())
}
