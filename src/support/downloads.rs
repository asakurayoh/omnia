//! Downloads from an address that someone else chose, like the image of a book or the document of an AI assistant.
//!
//! Such an address must never let anyone reach what only this server can: its own services, those of its network, or a
//! cloud's metadata. So only `https` addresses that lead to the public Internet are opened, and what counts is the
//! address that the connection is made to, not the one that a name had a moment before.

use std::error::Error as StdError;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;

use laravel::http::client::{
    self, Client, StreamedResponse,
    reqwest::{
        dns::{Addrs, Name, Resolve, Resolving},
        redirect,
    },
};
use laravel::http::header::LOCATION;
use laravel::prelude::*;
use laravel::stream::TryStreamExt;
use laravel::task;
use thiserror::Error;
use url::{Host, Url};

const TIMEOUT_SECONDS: i64 = 10;
const MOST_REDIRECTS: usize = 3;

/// Says nothing about Omnia nor whoever runs it.
const USER_AGENT: &str = "Mozilla/5.0 (compatible; downloader)";

/// Why nothing was downloaded, as a sentence for whoever gave the address.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum Refused {
    #[error("only an https address on the public Internet can be opened")]
    Address,
    #[error("the address redirects more than {MOST_REDIRECTS} times")]
    TooManyRedirects,
    #[error("the file is too large")]
    TooLarge,
    #[error("the address doesn't answer with a file")]
    NoFile,
    #[error("the address took too long to answer")]
    TimedOut,
}

/// The file at `address`, of `max_bytes` at most.
#[expect(
    clippy::manual_async_fn,
    reason = "declared `Send`: the compiler goes too deep to find it out from the routes"
)]
pub fn get(address: &str, max_bytes: usize) -> impl Future<Output = Result<Vec<u8>, Refused>> + Send {
    async move {
        // The timeout of a stream is for each chunk.
        task::timeout(TIMEOUT_SECONDS.seconds(), follow(address, max_bytes))
            .await
            .unwrap_or(Err(Refused::TimedOut))
    }
}

async fn follow(address: &str, max_bytes: usize) -> Result<Vec<u8>, Refused> {
    let client = Client::new().user_agent(USER_AGENT).configure_transport(|transport| {
        transport
            .https_only(true)
            .no_proxy()
            .redirect(redirect::Policy::none())
            .dns_resolver(Arc::new(PublicAddresses))
    });

    let mut url = Url::parse(address).map_err(|_| Refused::Address)?;
    for _ in 0..=MOST_REDIRECTS {
        if !may_open(&url) {
            return Err(Refused::Address);
        }
        let response = client
            .get(url.as_str())
            .stream()
            .await
            .map_err(|error| refusal(&error))?;

        if response.status().is_redirection() {
            let location = response.header(LOCATION.as_str()).ok_or(Refused::NoFile)?;
            url = url.join(location).map_err(|_| Refused::Address)?;
            continue;
        }
        if !response.status().is_success() {
            return Err(Refused::NoFile);
        }

        return read_within(response, max_bytes)
            .await
            .map_err(|_| Refused::NoFile)?
            .ok_or(Refused::TooLarge);
    }

    Err(Refused::TooManyRedirects)
}

/// The file of `response`, or `None` once it's larger than `max_bytes`, without reading the rest.
pub async fn read_within(response: StreamedResponse, max_bytes: usize) -> Result<Option<Vec<u8>>, client::Error> {
    let mut file = Vec::new();
    let mut chunks = response.chunks();
    while let Some(chunk) = chunks.try_next().await? {
        if file.len() + chunk.len() > max_bytes {
            return Ok(None);
        }
        file.extend_from_slice(&chunk);
    }

    Ok(Some(file))
}

/// Whether the address may be opened, as far as it says: a name is checked once resolved, by [`PublicAddresses`], which
/// the client never asks about an address written as numbers.
fn may_open(url: &Url) -> bool {
    let is_public_host = match url.host() {
        Some(Host::Domain(_)) => true,
        Some(Host::Ipv4(address)) => is_public(address.into()),
        Some(Host::Ipv6(address)) => is_public(address.into()),
        None => false,
    };

    url.scheme() == "https" && url.username().is_empty() && url.password().is_none() && is_public_host
}

/// Resolves names to their public addresses only: the client connects to one of those it gets here, without resolving
/// the name again.
struct PublicAddresses;

#[derive(Debug, Error)]
#[error("the name leads to no public address")]
struct NotPublic;

impl Resolve for PublicAddresses {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move { public_addresses(name.as_str()).await })
    }
}

async fn public_addresses(name: &str) -> Result<Addrs, Box<dyn StdError + Send + Sync>> {
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((name, 0))
        .await?
        .filter(|address| is_public(address.ip()))
        .collect();
    if addresses.is_empty() {
        return Err(io::Error::other(NotPublic).into());
    }

    Ok(Box::new(addresses.into_iter()))
}

fn refusal(error: &(dyn StdError + 'static)) -> Refused {
    let mut cause = Some(error);
    while let Some(error) = cause {
        let is_not_public = error.is::<NotPublic>()
            || error
                .downcast_ref::<io::Error>()
                .and_then(io::Error::get_ref)
                .is_some_and(|inner| inner.is::<NotPublic>());
        if is_not_public {
            return Refused::Address;
        }
        cause = error.source();
    }

    Refused::NoFile
}

/// Whether anyone on the Internet can reach the address: neither this machine, nor a private, local or link-local
/// network, nor a range kept for something else, nor an IPv6 address that hides an IPv4 one.
fn is_public(address: IpAddr) -> bool {
    match address.to_canonical() {
        IpAddr::V4(address) => is_public_v4(address),
        IpAddr::V6(address) => is_public_v6(address),
    }
}

fn is_public_v4(address: Ipv4Addr) -> bool {
    let [first, second, third, _] = address.octets();
    let is_reserved = match first {
        0 | 240..=255 => true,
        // Between a provider and its customers.
        100 => (64..128).contains(&second),
        192 => (second, third) == (0, 0) || (second, third) == (88, 99),
        // Between the machines of a benchmark.
        198 => matches!(second, 18 | 19),
        _ => false,
    };

    !is_reserved
        && !address.is_private()
        && !address.is_loopback()
        && !address.is_link_local()
        && !address.is_multicast()
        && !address.is_documentation()
}

/// Public addresses all start with `2000::/3`, less the ranges for protocols (`2001::/23`), documentation
/// (`2001:db8::/32`, `3fff::/20`) and IPv4 addresses (`2002::/16`).
fn is_public_v6(address: Ipv6Addr) -> bool {
    let [first, second, ..] = address.segments();
    let is_reserved = match first {
        0x2001 => second < 0x0200 || second == 0x0db8,
        0x2002 => true,
        0x3fff => second < 0x1000,
        _ => false,
    };

    (0x2000..0x4000).contains(&first) && !is_reserved
}

#[cfg(test)]
mod tests {
    use super::{is_public, public_addresses};

    #[test]
    fn only_addresses_of_the_internet_are_public() {
        for address in [
            "0.0.0.0",
            "10.1.2.3",
            "100.64.0.1",
            "127.0.0.1",
            "169.254.169.254",
            "172.16.0.1",
            "192.0.0.8",
            "192.0.2.1",
            "192.168.1.1",
            "198.18.0.1",
            "224.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "::ffff:127.0.0.1",
            "::ffff:192.168.1.1",
            "64:ff9b::a00:1",
            "2001::1",
            "2001:db8::1",
            "2002:7f00:1::",
            "fc00::1",
            "fe80::1",
            "ff02::1",
        ] {
            assert!(!is_public(address.parse().expect("an address")), "{address}");
        }

        for address in ["1.1.1.1", "100.128.0.1", "172.32.0.1", "2606:4700:4700::1111"] {
            assert!(is_public(address.parse().expect("an address")), "{address}");
        }
    }

    #[tokio::test]
    async fn a_name_that_leads_to_this_machine_resolves_to_nothing() {
        assert!(public_addresses("localhost").await.is_err());
    }
}
