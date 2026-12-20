use laravel::console::{Console, command};

use crate::actions::activity_log;
use crate::actions::google_credentials::{self, Rejected};
use crate::models::{Author, Setting};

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
) -> laravel::Result<u8> {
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
    let client_secret = client_secret.trim();
    let domain = domain.trim().to_lowercase();

    if client_id.is_empty() {
        console.error("Enter a client ID. To turn Google sign-in off, run google:disable.");
        console.error("Nothing was saved.");

        return Ok(1);
    }

    // Unlike the settings page, an empty secret never means "keep the saved one": this sets up a new client.
    if client_secret.is_empty() {
        console.error("A client ID needs a client secret.");
        console.error("Nothing was saved.");

        return Ok(1);
    }

    let configured = activity_log::as_author(
        Author::Console,
        google_credentials::configure(
            client_id,
            Some(client_secret),
            Some(domain.as_str()).filter(|domain| !domain.is_empty()),
        ),
    )
    .await?;

    if let Err(rejected) = configured {
        console.error(match rejected {
            Rejected::MissingClientId => "A client secret or a domain needs a client ID.",
            Rejected::MissingSecret => "A client ID needs a client secret.",
            Rejected::InvalidDomain => "Enter a domain only, like example.com.",
            Rejected::MalformedClientId => "A Google client ID ends with .apps.googleusercontent.com.",
            Rejected::UnknownClient => "Google has no OAuth client with this client ID.",
            Rejected::WrongSecret => "Google refused this client secret.",
            Rejected::Unreachable => "Google can't be reached to check the credentials. Try again later.",
        });
        console.error("Nothing was saved.");

        return Ok(1);
    }

    console.success("Google sign-in is configured.");

    Ok(0)
}
