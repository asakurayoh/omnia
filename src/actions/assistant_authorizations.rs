//! What an AI assistant asks for when it sends a user to the approval page, and where the user goes back with the
//! answer. Its address is checked before anything else: nobody is ever sent to one that the assistant's document doesn't
//! name.

use url::Url;

use crate::actions::assistant_clients::{Client, is_on_this_computer};

/// The query string of the approval page, as OAuth names it.
#[laravel::query]
pub struct AuthorizationRequest {
    response_type: Option<String>,
    client_id: Option<String>,
    redirect_uri: Option<String>,
    code_challenge: Option<String>,
    code_challenge_method: Option<String>,
    resource: Option<String>,
    state: Option<String>,
}

/// A request that a user can approve.
pub struct Authorization {
    pub client: Client,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub resource: String,
    state: Option<String>,
}

/// Why a request can't be approved.
#[derive(Debug)]
pub enum Refused {
    /// Nothing says where the user should go back, so they stay in Omnia.
    Stay(Problem),
    /// The address that tells the assistant what it did wrong.
    GoBack(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The assistant has no document that can be read.
    UnknownAssistant,
    /// Its document doesn't name the address to go back to.
    ForeignAddress,
}

impl Problem {
    pub fn message(self) -> &'static str {
        match self {
            Self::UnknownAssistant => "assistants.unknown_assistant",
            Self::ForeignAddress => "assistants.foreign_address",
        }
    }
}

/// The address of the MCP server, for which every token is made.
pub fn resource() -> String {
    format!("{}/mcp", issuer())
}

/// What names Omnia as the one that gives the tokens.
pub fn issuer() -> String {
    laravel::config().app.url.trim_end_matches('/').to_owned()
}

/// Whether `text` is the address of the MCP server.
pub fn is_resource(text: &str) -> bool {
    Url::parse(text).is_ok_and(|asked| Url::parse(&resource()).is_ok_and(|own| own == asked))
}

impl AuthorizationRequest {
    pub async fn check(self) -> Result<Authorization, Refused> {
        let client = match &self.client_id {
            Some(id) => Client::find(id).await,
            None => None,
        };
        let Some(client) = client else {
            return Err(Refused::Stay(Problem::UnknownAssistant));
        };
        let Some(redirect_uri) = self.redirect_uri.filter(|address| client.goes_back_to(address)) else {
            return Err(Refused::Stay(Problem::ForeignAddress));
        };

        let error = if self.response_type.as_deref() != Some("code") {
            Some("unsupported_response_type")
        } else if self.code_challenge_method.as_deref() != Some("S256")
            || !self.code_challenge.as_deref().is_some_and(is_challenge)
        {
            Some("invalid_request")
        } else if !self.resource.as_deref().is_some_and(is_resource) {
            Some("invalid_target")
        } else {
            None
        };
        if let Some(error) = error {
            return Err(Refused::GoBack(answer(
                &redirect_uri,
                self.state.as_deref(),
                ("error", error),
            )));
        }

        Ok(Authorization {
            client,
            redirect_uri,
            code_challenge: self.code_challenge.unwrap_or_default(),
            resource: resource(),
            state: self.state,
        })
    }
}

impl Authorization {
    /// Where the user goes back once they approved, with the `code`.
    pub fn approved(&self, code: &str) -> String {
        answer(&self.redirect_uri, self.state.as_deref(), ("code", code))
    }

    /// Where the user goes back without giving any access.
    pub fn cancelled(&self) -> String {
        answer(&self.redirect_uri, self.state.as_deref(), ("error", "access_denied"))
    }

    /// The site the user goes back to, or `None` for an application on their computer.
    pub fn site(&self) -> Option<String> {
        let url = Url::parse(&self.redirect_uri).ok()?;

        (!is_on_this_computer(&url)).then(|| url.host_str().map(str::to_owned))?
    }
}

/// The address to go back to, with an answer and what the assistant needs to check it: its own `state`, and who answers.
fn answer(redirect_uri: &str, state: Option<&str>, (name, value): (&str, &str)) -> String {
    let Ok(mut url) = Url::parse(redirect_uri) else {
        return redirect_uri.to_owned();
    };
    {
        let mut query = url.query_pairs_mut();
        query.append_pair(name, value).append_pair("iss", &issuer());
        if let Some(state) = state {
            query.append_pair("state", state);
        }
    }

    url.into()
}

/// A SHA-256 hash in the Base64 of web addresses.
fn is_challenge(text: &str) -> bool {
    text.len() == 43
        && text
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}
