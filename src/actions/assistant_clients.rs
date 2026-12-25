//! The programs that ask to connect as AI assistants. Each is known by the address of a public document that describes
//! it (Client ID Metadata Document), so nothing is registered here.

use serde::Deserialize;
use url::Url;

use crate::support::downloads;
use crate::support::invisible::is_invisible;

const LARGEST_DOCUMENT: usize = 64 * 1024;
const LONGEST_ADDRESS: usize = 2048;
const LONGEST_NAME: usize = 100;

/// The hosts of an application on the user's own computer, whose port changes each time.
const THIS_COMPUTER: [&str; 2] = ["localhost", "127.0.0.1"];

pub struct Client {
    pub id: String,
    /// The name it gives itself, on one line.
    pub name: String,
    redirect_uris: Vec<String>,
}

#[derive(Deserialize)]
struct Document {
    client_id: String,
    client_name: String,
    redirect_uris: Vec<String>,
}

impl Client {
    /// The client whose document is at the address `id`, or `None` when it has none that can be used.
    pub async fn find(id: &str) -> Option<Self> {
        if !is_client_id(id) {
            return None;
        }
        let document = match downloads::get(id, LARGEST_DOCUMENT).await {
            Ok(document) => document,
            Err(refused) => {
                tracing::warn!(%refused, client = id, "The document of an AI assistant can't be read");
                return None;
            }
        };

        Self::read(id, &document)
    }

    fn read(id: &str, document: &[u8]) -> Option<Self> {
        let document: Document = serde_json::from_slice(document).ok()?;
        // Or anyone could publish a document that says to be another.
        if document.client_id != id {
            return None;
        }
        let name = one_line(&document.client_name);

        (!name.is_empty()).then_some(Self {
            id: document.client_id,
            name,
            redirect_uris: document.redirect_uris,
        })
    }

    /// Whether its document lets users go back to `address`: written the same, but for the port of an application on
    /// their computer.
    pub fn goes_back_to(&self, address: &str) -> bool {
        let Some(asked) = return_address(address) else {
            return false;
        };

        self.redirect_uris.iter().any(|allowed| {
            allowed == address
                || return_address(allowed).is_some_and(|mut allowed| {
                    // Each side keeps its own host: `localhost` isn't `127.0.0.1`.
                    is_on_this_computer(&allowed)
                        && is_on_this_computer(&asked)
                        && allowed.set_port(asked.port()).is_ok()
                        && allowed == asked
                })
        })
    }
}

/// The address `text`, if a user may go back to it: a site with `https`, or an application on their computer.
fn return_address(text: &str) -> Option<Url> {
    let url = Url::parse(text).ok()?;
    let is_accepted = (url.scheme() == "https" || is_on_this_computer(&url))
        && text.len() <= LONGEST_ADDRESS
        && has_no_secret(&url)
        && url.fragment().is_none();

    is_accepted.then_some(url)
}

pub fn is_on_this_computer(url: &Url) -> bool {
    url.scheme() == "http" && url.host_str().is_some_and(|host| THIS_COMPUTER.contains(&host))
}

/// An `https` address with a path, written as a browser writes it, so that a document has a single one.
fn is_client_id(id: &str) -> bool {
    id.len() <= LONGEST_ADDRESS
        && Url::parse(id).is_ok_and(|url| {
            url.scheme() == "https"
                && url.path() != "/"
                && url.fragment().is_none()
                && has_no_secret(&url)
                && url.as_str() == id
        })
}

fn has_no_secret(url: &Url) -> bool {
    url.username().is_empty() && url.password().is_none()
}

/// The name without what could make the approval page say something else: line breaks and characters that don't show,
/// like those that turn the text around.
fn one_line(name: &str) -> String {
    let shown: String = name
        .chars()
        .map(|character| if character.is_whitespace() { ' ' } else { character })
        .filter(|character| !is_invisible(*character))
        .take(LONGEST_NAME)
        .collect();

    shown.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Client;

    const ID: &str = "https://assistant.example/client.json";

    fn client(redirect_uris: &[&str]) -> Client {
        let document = json!({ "client_id": ID, "client_name": "Claude", "redirect_uris": redirect_uris });

        Client::read(ID, document.to_string().as_bytes()).expect("a client")
    }

    #[test]
    fn a_site_is_the_same_only_when_written_the_same() {
        let client = client(&["https://claude.example/callback"]);

        assert!(client.goes_back_to("https://claude.example/callback"));
        for address in [
            "https://claude.example/callback/",
            "https://claude.example/callback?next=/",
            "https://claude.example/callback#here",
            "https://claude.example:8443/callback",
            "https://evil.example/callback",
            "https://claude.example.evil.example/callback",
            "https://claude.example@evil.example/callback",
            "http://claude.example/callback",
            "//claude.example/callback",
            "",
        ] {
            assert!(!client.goes_back_to(address), "{address}");
        }
    }

    #[test]
    fn an_application_on_the_computer_has_any_port() {
        let client = client(&["http://localhost/callback", "http://127.0.0.1:1234/callback"]);

        for address in [
            "http://localhost/callback",
            "http://localhost:51234/callback",
            "http://127.0.0.1:9/callback",
        ] {
            assert!(client.goes_back_to(address), "{address}");
        }
        for address in [
            "http://localhost:51234/other",
            "https://localhost:51234/callback",
            "http://localhost.evil.example:51234/callback",
            "http://127.0.0.2:51234/callback",
            "http://user@localhost:51234/callback",
        ] {
            assert!(!client.goes_back_to(address), "{address}");
        }
    }

    #[test]
    fn a_script_is_never_an_address_to_go_back_to() {
        let script = "javascript:alert(1)";

        assert!(!client(&[script]).goes_back_to(script));
    }

    #[test]
    fn a_document_describes_only_the_client_at_its_own_address() {
        let document =
            json!({ "client_id": "https://claude.example/client.json", "client_name": "Claude", "redirect_uris": [] });

        assert!(Client::read(ID, document.to_string().as_bytes()).is_none());
    }

    #[test]
    fn a_name_stays_on_one_line() {
        let document =
            json!({ "client_id": ID, "client_name": " Claude\n\u{202e}by  you ", "redirect_uris": [] }).to_string();

        assert_eq!(
            Client::read(ID, document.as_bytes()).expect("a client").name,
            "Claude by you"
        );
    }
}
