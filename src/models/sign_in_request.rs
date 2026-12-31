use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// Someone asked for a sign-in code. The session of their browser keeps the ID, so that the code works only there.
///
/// It exists for any address, with or without an account.
#[model(connection = "postgres")]
pub struct SignInRequest {
    pub id: Ulid,
    pub email: String,
    /// The IPv4 address, or the IPv6 network, that asked.
    pub network: String,
    /// Whether to stay signed in.
    pub remember: bool,
    /// Missing until the job creates the code.
    #[serde(skip)]
    pub code_hash: Option<PasswordHash>,
    #[default]
    pub tries: i16,
    /// Whether a command replaced the code, which the job must then leave alone.
    #[default]
    pub rescued: bool,
    pub expires_at: Timestamp,
    /// When the code was used, or replaced by a new request.
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl SignInRequest {
    /// Where the session keeps the ID of the request.
    pub const SESSION_KEY: &str = "sign_in_request";

    /// The request that this browser made, even if its code no longer works.
    pub async fn of(session: &Session) -> laravel::Result<Option<Self>> {
        match session.get::<Ulid>(Self::SESSION_KEY) {
            Some(id) => Self::find(id).await,
            None => Ok(None),
        }
    }

    pub fn is_open(&self) -> bool {
        self.closed_at.is_none() && self.expires_at > laravel::now().timestamp()
    }
}
