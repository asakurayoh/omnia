//! The `security` activity log: sign-ins, refused sign-ins and sign-outs, with the network address they came from.
//!
//! Refusals come from visitors, so each network address gets at most 20 recorded refusals an hour, and an email
//! address locked out after too many wrong codes gets none: anyone can try codes, but nobody can fill the log with
//! them.

use std::net::IpAddr;

use laravel::rate_limit::{self, Limit};
use serde::Serialize;
use serde_json::json;

use crate::actions::activity_log::{self, Entry};
use crate::models::{Author, LogName, User};

const REFUSALS_PER_ADDRESS: Limit = Limit::per_hour(20);

/// How a user signed in, or tried to.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    Code,
    Google,
    /// Only locally, as any user.
    DevToolbar,
}

/// Why a sign-in was refused.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// A wrong or expired code.
    CodeInvalid,
    /// A Google account outside the Workspace domain the settings require.
    GoogleDomain,
    /// A Google account that belongs to no user.
    GoogleUnknown,
}

pub async fn signed_in(user: &User, method: Method, ip: IpAddr) -> laravel::Result<()> {
    record("signed_in", Some(user), json!({ "method": method, "ip": ip })).await
}

/// A sign-in refused for `reason`, as `email` if known.
pub async fn sign_in_refused(email: Option<&str>, method: Method, reason: Reason, ip: IpAddr) -> laravel::Result<()> {
    if rate_limit::attempt(&format!("sign-in-refusals-logged:{ip}"), REFUSALS_PER_ADDRESS)
        .await?
        .is_err()
    {
        return Ok(());
    }

    activity_log::as_author(
        Author::Visitor,
        record(
            "sign_in_refused",
            None,
            json!({ "method": method, "email": email, "reason": reason, "ip": ip }),
        ),
    )
    .await
}

pub async fn signed_out(user: &User, ip: IpAddr) -> laravel::Result<()> {
    record("signed_out", Some(user), json!({ "ip": ip })).await
}

async fn record(event: &str, user: Option<&User>, properties: serde_json::Value) -> laravel::Result<()> {
    let entry = Entry::new(LogName::Security, event).with(properties);

    match user {
        Some(user) => entry.by(user),
        None => entry,
    }
    .record()
    .await
}
