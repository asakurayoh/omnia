//! Sign-ins and sign-outs, in the `security` activity log, and refused sign-ins, in the server's logs, with the network
//! address they came from.
//!
//! Refusals come from visitors, so each network address gets at most 20 logged refusals an hour, and an email address
//! locked out after too many wrong codes gets none: anyone can try codes, but nobody can fill the logs with them.

use std::net::IpAddr;

use laravel::rate_limit::{self, Limit};
use serde::Serialize;
use serde_json::json;

use crate::actions::activity_log::Entry;
use crate::models::{LogName, User};
use crate::support::network::network;

const REFUSALS_PER_ADDRESS: Limit = Limit::per_hour(20);

/// How a user signed in, or tried to.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    Code,
    Google,
}

/// Why a sign-in was refused.
#[derive(Clone, Copy, Debug)]
pub enum Reason {
    /// A wrong or expired code.
    CodeInvalid,
    /// A Google account outside the Workspace domain the settings require.
    GoogleDomain,
    /// A Google account that belongs to no user.
    GoogleUnknown,
}

pub async fn signed_in(user: &User, method: Method, ip: IpAddr) -> laravel::Result<()> {
    record("signed_in", user, json!({ "method": method, "ip": ip })).await
}

/// A sign-in refused for `reason`, as `email` if known: a line of the server's logs, not an entry of the activity log.
pub async fn sign_in_refused(email: Option<&str>, method: Method, reason: Reason, ip: IpAddr) -> laravel::Result<()> {
    if rate_limit::attempt(
        &format!("sign-in-refusals-logged:{}", network(ip)),
        REFUSALS_PER_ADDRESS,
    )
    .await?
    .is_ok()
    {
        tracing::warn!(email, ?method, ?reason, %ip, "Sign-in refused");
    }

    Ok(())
}

pub async fn signed_out(user: &User, ip: IpAddr) -> laravel::Result<()> {
    record("signed_out", user, json!({ "ip": ip })).await
}

async fn record(event: &str, user: &User, properties: serde_json::Value) -> laravel::Result<()> {
    Entry::new(LogName::Security, event)
        .by(user)
        .with(properties)
        .record()
        .await
}
