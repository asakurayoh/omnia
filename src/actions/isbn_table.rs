//! Keeps the table that places the hyphens of ISBNs up to date with the International ISBN Agency's public file, and
//! the stored titles with it. The schedule runs it every week, and `isbn:update` at once.

use laravel::db;
use laravel::http::client::{self, reqwest::redirect};
use laravel::prelude::*;
use laravel::stream::TryStreamExt;
use laravel::task;
use laravel::time::Timestamp;
use laravel::time::fmt::rfc2822::DateTimeParser;
use roxmltree::{Document, Node, ParsingOptions};
use thiserror::Error;

use crate::models::{EntityType, IsbnRange, IsbnRanges, IsbnTable, Titles};

pub const FILE_URL: &str = "https://www.isbn-international.org/export_rangemessage.xml";

/// Says nothing about Omnia nor whoever runs it.
pub const USER_AGENT: &str = "isbn-ranges";

/// About ten times the file.
pub const LARGEST_FILE: usize = 2 * 1024 * 1024;

/// About five times the elements and texts of the file.
const MOST_NODES: u32 = 100_000;

const DOWNLOAD_SECONDS: i64 = 60;

/// What a file that could be used changed.
#[derive(Debug, PartialEq, Eq)]
pub enum Updated {
    Replaced,
    /// It has the ranges of the table already.
    Unchanged,
}

/// Why the table stays as it was.
#[derive(Debug, Error)]
pub enum Refused {
    #[error("the file couldn't be downloaded: {0}")]
    Download(#[from] client::Error),
    #[error("the file took too long to download")]
    TimedOut,
    #[error("the file is too large")]
    TooLarge,
    #[error("the file can't be read, or its ranges can't be right")]
    Unreadable,
    #[error("the file is dated in the future, which would refuse the next ones")]
    FromTheFuture,
    #[error("the file is older than the table")]
    Older,
}

/// Download the agency's file and replace the table if its ranges changed, with the titles that show an ISBN. A failure
/// is logged, and changes nothing. The activity log has no entry for it: nobody's data changes.
pub async fn update() -> laravel::Result<Result<Updated, Refused>> {
    let updated = match download().await.and_then(|file| read(&file)) {
        Ok((ranges, published_at)) => replace(ranges, published_at).await?,
        Err(refused) => Err(refused),
    };
    if let Err(refused) = &updated {
        tracing::error!(%refused, "The ISBN table wasn't updated");
    }

    Ok(updated)
}

/// The agency's file, from its own address only: a redirect is an error.
async fn download() -> Result<Vec<u8>, Refused> {
    let download = async {
        let mut chunks = client::get(FILE_URL)
            .user_agent(USER_AGENT)
            .configure_transport(|transport| transport.https_only(true).redirect(redirect::Policy::none()))
            .ensure_successful()
            .stream()
            .await?
            .chunks();

        let mut file = Vec::new();
        while let Some(chunk) = chunks.try_next().await? {
            if file.len() + chunk.len() > LARGEST_FILE {
                return Err(Refused::TooLarge);
            }
            file.extend_from_slice(&chunk);
        }

        Ok(file)
    };

    // The timeout of a stream is for each chunk.
    task::timeout(DOWNLOAD_SECONDS.seconds(), download)
        .await
        .unwrap_or(Err(Refused::TimedOut))
}

/// The ranges of the file and its date.
fn read(file: &[u8]) -> Result<(IsbnRanges, Timestamp), Refused> {
    let (ranges, published_at) = parse(file).ok_or(Refused::Unreadable)?;
    if published_at > laravel::now().plus(1.day()).into() {
        return Err(Refused::FromTheFuture);
    }

    Ok((ranges, published_at))
}

fn parse(file: &[u8]) -> Option<(IsbnRanges, Timestamp)> {
    // The file declares its elements in a DTD. The parser reads nothing outside the file, and limits its entities.
    let options = ParsingOptions {
        allow_dtd: true,
        nodes_limit: MOST_NODES,
        ..ParsingOptions::default()
    };
    let document = Document::parse_with_options(str::from_utf8(file).ok()?, options).ok()?;
    let message = document.root_element();
    if !message.has_tag_name("ISBNRangeMessage") {
        return None;
    }

    let published_at = DateTimeParser::new()
        .parse_timestamp(text(message, "MessageDate")?)
        .ok()?;
    let groups = children(child(message, "RegistrationGroups")?, "Group")
        .map(|group| {
            let ranges = children(child(group, "Rules")?, "Rule")
                .map(range)
                .collect::<Option<_>>()?;

            Some((text(group, "Prefix")?.to_owned(), ranges))
        })
        .collect::<Option<_>>()?;

    Some((IsbnRanges::of(groups)?, published_at))
}

/// A rule of the file, like `0000000-1999999` with a length of 2.
fn range(rule: Node) -> Option<IsbnRange> {
    let (first, last) = text(rule, "Range")?.split_once('-')?;
    let number = |digits: &str| (digits.len() == 7).then(|| digits.parse().ok()).flatten();

    Some(IsbnRange {
        first: number(first)?,
        last: number(last)?,
        publisher_length: text(rule, "Length")?.parse().ok()?,
    })
}

fn children<'a, 'input: 'a>(node: Node<'a, 'input>, name: &'static str) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(move |child| child.has_tag_name(name))
}

fn child<'a, 'input>(node: Node<'a, 'input>, name: &'static str) -> Option<Node<'a, 'input>> {
    children(node, name).next()
}

fn text<'a>(node: Node<'a, '_>, name: &'static str) -> Option<&'a str> {
    child(node, name)?.text().map(str::trim)
}

/// Replace the table if its ranges changed, and give the items and the entities whose title or subtitle shows an ISBN
/// their new one. The locks keep the saves waiting: a title made with the former table would stay.
async fn replace(ranges: IsbnRanges, published_at: Timestamp) -> laravel::Result<Result<Updated, Refused>> {
    db::transaction(async move |_| {
        EntityType::lock_all().await?;
        let stored = IsbnTable::query().first().await?;
        if published_at < IsbnTable::date(stored.as_ref()) {
            return Ok(Err(Refused::Older));
        }
        if stored.is_some_and(|table| table.ranges == ranges) {
            return Ok(Ok(Updated::Unchanged));
        }
        IsbnTable::replace(ranges, published_at).await?;

        let titles = Titles::read().await?;
        titles.refresh_types(&titles.showing_isbns()).await?;

        Ok(Ok(Updated::Replaced))
    })
    .await
}
