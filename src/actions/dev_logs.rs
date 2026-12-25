//! The application's latest logs, for the dev toolbar's page. `src/config/logging.rs` writes them locally, as JSON.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use laravel::prelude::*;
use laravel::task;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The address of the page, whose own requests are left out: it refreshes itself, and would fill the list.
pub const PAGE: &str = "/_dev/logs";

/// How many entries the page shows.
pub const SHOWN: usize = 200;

/// A file starts at midnight UTC, so the last entries may be in the one before.
const FILES: usize = 2;

/// How much of the end of each file is read: a page left open writes about 400 KB an hour of its own requests, which must
/// not push the other entries out.
const TAIL: u64 = 8 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warning,
    Error,
}

/// One entry, as the page shows it.
#[derive(Debug, PartialEq, Serialize)]
pub struct Entry {
    time: String,
    level: String,
    message: String,
    /// The module that wrote it.
    target: String,
    /// The request, command, job or task it comes from.
    source: Option<String>,
    /// Its other values, like the status of a request or the causes of an error.
    details: Vec<(String, String)>,
}

/// The page's filters: entries at least as serious as `level`, whose text contains `search`.
#[derive(Default)]
pub struct Filters {
    pub level: Option<Level>,
    pub search: String,
}

impl Filters {
    fn keep(&self, level: Level, entry: &Entry) -> bool {
        let search = self.search.trim().to_lowercase();

        self.level.is_none_or(|minimum| level >= minimum)
            && (search.is_empty() || entry.texts().any(|text| text.to_lowercase().contains(&search)))
    }
}

impl Entry {
    /// The level and the entry of a line, or `None` for one that isn't JSON or that the page itself caused.
    fn parse(line: &str) -> Option<(Level, Self)> {
        let line: Map<String, Value> = serde_json::from_str(line).ok()?;
        if line.get("request").is_some_and(|request| request["path"] == PAGE) {
            return None;
        }

        let level = Level::deserialize(line.get("level")?).ok()?;
        let entry = Self {
            time: text(line.get("time")?),
            level: text(line.get("level")?),
            message: line.get("message").map(text).unwrap_or_default(),
            target: line.get("target").map(text).unwrap_or_default(),
            source: source(&line),
            details: ["fields", "error", "context"]
                .iter()
                .filter_map(|group| line.get(*group)?.as_object())
                .flatten()
                .map(|(name, value)| (name.clone(), text(value)))
                .collect(),
        };

        Some((level, entry))
    }

    /// Everything the page shows of it but its time and its level.
    fn texts(&self) -> impl Iterator<Item = &str> {
        [&self.message, &self.target]
            .into_iter()
            .chain(&self.source)
            .chain(self.details.iter().flat_map(|(name, value)| [name, value]))
            .map(String::as_str)
    }
}

/// The latest entries that `filters` keep, newest first. A line written in another format is left out.
pub async fn latest(filters: Filters) -> laravel::Result<Vec<Entry>> {
    let config = laravel::config();
    let folder = config.app.base_path.join(&config.logging.path);

    Ok(task::spawn_blocking(move || read_latest(&folder, &filters)).await??)
}

fn read_latest(folder: &Path, filters: &Filters) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();

    for path in newest_files(folder)? {
        if entries.len() == SHOWN {
            break;
        }
        let tail = read_tail(&path)?;
        let kept = tail
            .lines()
            .rev()
            .filter_map(Entry::parse)
            .filter(|(level, entry)| filters.keep(*level, entry))
            .map(|(_, entry)| entry);
        entries.extend(kept.take(SHOWN - entries.len()));
    }

    Ok(entries)
}

/// The last daily files, newest first: their names, like `laravel.2026-12-25.log`, sort by date. The folder is missing
/// until something is logged.
fn newest_files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let files = match fs::read_dir(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        files => files?,
    };
    let mut paths = files.map(|file| Ok(file?.path())).collect::<io::Result<Vec<_>>>()?;
    paths.retain(|path| path.extension().is_some_and(|extension| extension == "log"));
    paths.sort_unstable_by(|a, b| b.cmp(a));
    paths.truncate(FILES);

    Ok(paths)
}

/// The end of a file. Its first line may be cut, and is then left out since it isn't JSON.
fn read_tail(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(TAIL)))?;

    let mut tail = Vec::new();
    file.read_to_end(&mut tail)?;

    Ok(String::from_utf8_lossy(&tail).into_owned())
}

/// What the entry comes from: a request by its method and path, anything else by its name.
fn source(line: &Map<String, Value>) -> Option<String> {
    if let Some(request) = line.get("request") {
        return Some(format!("{} {}", text(&request["method"]), text(&request["path"])));
    }

    ["job", "workflow", "scheduled_task", "tick", "command"]
        .iter()
        .find_map(|kind| line.get(*kind)?.get("name"))
        .map(text)
}

/// A value without the quotes of JSON, and a list, like the causes of an error, as a sentence.
fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(values) => values.iter().map(text).collect::<Vec<_>>().join(", "),
        value => value.to_string(),
    }
}
