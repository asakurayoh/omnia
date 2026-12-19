use laravel::console::{Console, command};

use crate::models::Setting;

/// Set up Google sign-in: shows how to create the OAuth client, then saves its credentials.
#[command("google:configure")]
pub async fn google_configure(
    /// The OAuth client ID, to skip its prompt.
    #[arg(long)]
    client_id: Option<String>,
    /// The OAuth client secret, to skip its prompt.
    #[arg(long)]
    client_secret: Option<String>,
    /// Only let accounts of this Google Workspace domain sign in, like example.com.
    #[arg(long)]
    domain: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    console.note(
        "Create the OAuth client",
        format!(
            "1. Open https://console.cloud.google.com/apis/credentials\n\
             2. Configure the OAuth consent screen if Google asks for it.\n\
             3. Create credentials > OAuth client ID, of type \"Web application\".\n\
             4. Add this authorized redirect URI: {}\n\
             5. Copy the client ID and client secret Google shows.",
            Setting::google_callback_url(),
        ),
    );

    let client_id = match client_id {
        Some(client_id) => client_id,
        None => console.ask("Client ID").required(true).await?,
    };
    let client_secret = match client_secret {
        Some(client_secret) => client_secret,
        None => console.password("Client secret").required(true).await?,
    };
    let domain = match domain {
        Some(domain) => domain,
        None => console.ask("Google Workspace domain (optional)").default("").await?,
    };

    let client_id = client_id.trim();
    let domain = domain.trim().to_lowercase();
    let mut settings = Setting::current().await?;
    settings
        .save_google(
            client_id,
            Some(client_secret.trim()),
            Some(domain.as_str()).filter(|domain| !domain.is_empty()),
        )
        .await?;

    if client_id.is_empty() {
        console.success("Google sign-in is turned off.");
    } else {
        console.success("Google sign-in is configured.");
    }

    Ok(())
}
