//! Connects AI assistants to a user's account with OAuth 2.1, and ends their access. `docs/mcp.md` has the whole flow.
//!
//! - A user approves an assistant: `approve` gives a code, which works once, for 10 minutes, and only for whoever holds
//!   the secret that it was asked with (PKCE).
//! - The assistant exchanges it for two tokens: one that opens the collection for an hour, and one that renews both.
//! - Each renewal replaces both. One made with a token already used means that it was copied: the connection ends.
//!
//! Only the hashes of the codes and the tokens are kept, and they are never logged. Every write that gives access locks
//! the user's row first, as `email_changes` does, so an email that changes meanwhile ends that access too.

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::activity_log::{self, Entry};
use crate::actions::assistant_authorizations::Authorization;
use crate::models::{Assistant, AssistantCode, Author, LogName, User};
use crate::support::tokens;

const CODE_MINUTES: i64 = 10;
const ACCESS_SECONDS: i64 = 60 * 60;
/// An assistant that isn't used for this long is disconnected.
const UNUSED_DAYS: i64 = 90;

/// What a refresh token has between its two parts.
const SEPARATOR: char = '.';

/// The tokens as the assistant gets them: they are never shown again.
#[derive(Serialize)]
pub struct Tokens {
    access_token: String,
    token_type: &'static str,
    expires_in: i64,
    refresh_token: String,
    scope: &'static str,
}

/// The code, the token or what comes with it isn't right: the assistant never learns why.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidGrant;

/// What an assistant sends to exchange its code.
pub struct Exchange<'a> {
    pub code: &'a str,
    pub client_id: &'a str,
    pub redirect_uri: &'a str,
    pub code_verifier: &'a str,
}

/// What a connection may do, as OAuth names it.
pub fn scope(can_write: bool) -> &'static str {
    if can_write { "read write" } else { "read" }
}

/// Why a connection ends without its user asking.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Reason {
    /// A refresh token was used again.
    TokenReused,
    Unused,
}

/// The user's assistants, last used first.
pub async fn of(user: &User) -> laravel::Result<Vec<Assistant>> {
    Assistant::query()
        .filter(Assistant::user_id.eq(user.id))
        .filter(Assistant::last_used_at.gt(unused_cutoff()))
        .order_by(Assistant::last_used_at.desc())
        .order_by(Assistant::id.desc())
        .get()
        .await
}

/// The code to send back to the assistant that `user` approved, or `None` when the user changed since the request signed
/// them in, such as by an email change that ended their sessions.
pub async fn approve(user: &User, authorization: &Authorization, can_write: bool) -> laravel::Result<Option<String>> {
    db::transaction(async |_| {
        if User::lock(user.id)
            .await?
            .is_none_or(|current| current.updated_at != user.updated_at)
        {
            return Ok(None);
        }

        let code = tokens::random();
        create!(AssistantCode {
            user_id: user.id,
            hashed_code: tokens::hashed(&code),
            client_id: &authorization.client.id,
            client_name: &authorization.client.name,
            redirect_uri: &authorization.redirect_uri,
            code_challenge: &authorization.code_challenge,
            resource: &authorization.resource,
            can_write,
            expires_at: laravel::now().plus(CODE_MINUTES.minutes()),
        })
        .await?;

        Ok(Some(code))
    })
    .await
}

/// Connect the assistant that holds the code.
pub async fn connect(exchange: Exchange<'_>) -> laravel::Result<Result<Tokens, InvalidGrant>> {
    let by_code = AssistantCode::hashed_code.eq(tokens::hashed(exchange.code));
    let Some(unlocked) = AssistantCode::first_where(by_code).await? else {
        return Ok(Err(InvalidGrant));
    };

    db::transaction(async |_| {
        let Some(user) = User::lock(unlocked.user_id).await? else {
            return Ok(Err(InvalidGrant));
        };
        // Read again under the lock, which another use of the code or an email change may have been holding...
        let is_right = |code: &AssistantCode| {
            code.expires_at > laravel::now().timestamp()
                && code.client_id == exchange.client_id
                && code.redirect_uri == exchange.redirect_uri
                && code.code_challenge == tokens::hashed(exchange.code_verifier)
        };
        let Some(code) = AssistantCode::find(unlocked.id).await?.filter(is_right) else {
            return Ok(Err(InvalidGrant));
        };

        let (family, issued) = (tokens::random(), Issued::new());
        let tokens = issued.tokens(&family, code.can_write);
        let assistant = create!(Assistant {
            user_id: user.id,
            client_id: &code.client_id,
            name: &code.client_name,
            can_write: code.can_write,
            hashed_access_token: tokens::hashed(&issued.access),
            access_token_expires_at: access_expiry(),
            hashed_refresh_family: tokens::hashed(&family),
            hashed_refresh_token: tokens::hashed(&issued.refresh),
            last_used_at: laravel::now(),
        })
        .await?;
        code.delete().await?;
        entry("assistant_connected", &assistant, None)
            .by(&user)
            .record()
            .await?;

        Ok(Ok(tokens))
    })
    .await
}

/// Replace both tokens of the connection that `refresh_token` renews.
pub async fn renew(refresh_token: &str, client_id: &str) -> laravel::Result<Result<Tokens, InvalidGrant>> {
    let Some((family, secret)) = refresh_token.split_once(SEPARATOR) else {
        return Ok(Err(InvalidGrant));
    };
    let of_family = || {
        Assistant::query()
            .filter(Assistant::hashed_refresh_family.eq(tokens::hashed(family)))
            .filter(Assistant::client_id.eq(client_id))
    };
    let Some(unlocked) = of_family().first().await? else {
        return Ok(Err(InvalidGrant));
    };

    db::transaction(async |_| {
        let Some(user) = User::lock(unlocked.user_id).await? else {
            return Ok(Err(InvalidGrant));
        };
        let Some(assistant) = of_family().lock_for_update().first().await? else {
            return Ok(Err(InvalidGrant));
        };
        if assistant.last_used_at <= unused_cutoff() {
            return Ok(Err(InvalidGrant));
        }
        // Only whoever had one of its refresh tokens knows the family: this one was replaced already.
        if assistant.hashed_refresh_token != tokens::hashed(secret) {
            entry("assistant_disconnected", &assistant, Some(Reason::TokenReused))
                .by(&user)
                .record()
                .await?;
            assistant.delete().await?;

            return Ok(Err(InvalidGrant));
        }

        let issued = Issued::new();
        let tokens = issued.tokens(family, assistant.can_write);
        update!(Assistant::query().filter(Assistant::id.eq(assistant.id)) {
            hashed_access_token: tokens::hashed(&issued.access),
            access_token_expires_at: access_expiry(),
            hashed_refresh_token: tokens::hashed(&issued.refresh),
            last_used_at: laravel::now(),
        })
        .await?;

        Ok(Ok(tokens))
    })
    .await
}

/// The assistant whose access token is `token`, with its user, while it works.
pub async fn authenticate(token: &str) -> laravel::Result<Option<Assistant>> {
    let assistant = Assistant::query()
        .with(Assistant::user)
        .filter(Assistant::hashed_access_token.eq(tokens::hashed(token)))
        .filter(Assistant::access_token_expires_at.gt(laravel::now()))
        .filter(Assistant::last_used_at.gt(unused_cutoff()))
        .first()
        .await?;

    if let Some(assistant) = &assistant {
        update!(Assistant::query()
            .filter(Assistant::id.eq(assistant.id))
            .filter(Assistant::last_used_at.lt(laravel::now().minus(1.minute()))) {
            last_used_at: laravel::now(),
        })
        .await?;
    }

    Ok(assistant)
}

/// End the access of an assistant, as its user asks.
pub async fn disconnect(assistant: Assistant) -> laravel::Result<()> {
    db::transaction(async move |_| {
        entry("assistant_disconnected", &assistant, None).record().await?;

        assistant.delete().await
    })
    .await
}

/// End the access of every assistant of the user, and of those about to get one. The caller locks the user's row and
/// logs why.
pub async fn end_all(user: u64) -> laravel::Result<()> {
    AssistantCode::query()
        .filter(AssistantCode::user_id.eq(user))
        .delete()
        .await?;
    Assistant::query().filter(Assistant::user_id.eq(user)).delete().await?;

    Ok(())
}

/// Delete the codes that expired and the assistants unused for too long, which no longer work. The scheduler runs it
/// every hour.
pub async fn prune() -> laravel::Result<()> {
    AssistantCode::query()
        .filter(AssistantCode::expires_at.le(laravel::now()))
        .delete()
        .await?;

    let unused = Assistant::query()
        .filter(Assistant::last_used_at.le(unused_cutoff()))
        .get()
        .await?;
    activity_log::as_author(Author::Console, async {
        for assistant in unused {
            db::transaction(async move |_| {
                let user = User::find_or_fail(assistant.user_id).await?;
                let mut properties = described(&assistant, Some(Reason::Unused));
                // The author is the console, so nothing else says whose it was.
                properties["user"] = user.name.into();
                Entry::new(LogName::Security, "assistant_disconnected")
                    .with(properties)
                    .record()
                    .await?;

                assistant.delete().await
            })
            .await?;
        }

        Ok(())
    })
    .await
}

/// The entry of the security log about an assistant, by whoever is acting.
fn entry<'a>(event: &'a str, assistant: &Assistant, reason: Option<Reason>) -> Entry<'a> {
    Entry::new(LogName::Security, event).with(described(assistant, reason))
}

fn described(assistant: &Assistant, reason: Option<Reason>) -> Value {
    let mut properties = json!({ "name": assistant.name, "can_write": assistant.can_write });
    if let Some(reason) = reason {
        properties["reason"] = json!(reason);
    }

    properties
}

/// A pair of new tokens: only the hashes of these are kept.
struct Issued {
    access: String,
    refresh: String,
}

impl Issued {
    fn new() -> Self {
        Self {
            access: tokens::random(),
            refresh: tokens::random(),
        }
    }

    fn tokens(&self, family: &str, can_write: bool) -> Tokens {
        Tokens {
            access_token: self.access.clone(),
            token_type: "Bearer",
            expires_in: ACCESS_SECONDS,
            refresh_token: format!("{family}{SEPARATOR}{}", self.refresh),
            scope: scope(can_write),
        }
    }
}

fn access_expiry() -> Timestamp {
    laravel::now().plus(ACCESS_SECONDS.seconds()).into()
}

/// An assistant last used before this no longer works.
fn unused_cutoff() -> Timestamp {
    laravel::now().minus(UNUSED_DAYS.days()).into()
}
