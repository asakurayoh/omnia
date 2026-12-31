//! The log files of the `daily` channel, for the developer toolbar.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// How many entries to show.
const MOST: usize = 100;
/// How much of the end of a file to read: a busy day can make it huge.
const TAIL: u64 = 2 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Trace,
    Debug,
    #[default]
    Info,
    Warning,
    Error,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Entry {
    pub time: String,
    pub level: Level,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub target: String,
    /// The request, the job, the fields and the rest.
    #[serde(flatten)]
    pub details: Map<String, Value>,
}

/// The latest entries of at least this level that contain the search, the newest first.
pub fn latest(directory: &Path, level: Level, search: &str) -> io::Result<Vec<Entry>> {
    let search = search.to_lowercase();
    let mut entries = Vec::new();

    for file in files(directory)? {
        let lines = tail(&file)?;
        let found = lines
            .lines()
            .rev()
            .filter_map(|line| serde_json::from_str::<Entry>(line).ok())
            .filter(|entry| entry.level >= level && !is_noise(entry) && matches(entry, &search));
        entries.extend(found.take(MOST - entries.len()));
        if entries.len() == MOST {
            break;
        }
    }

    Ok(entries)
}

/// Whether the entry has the search in one of its values. The names of its fields are the same everywhere.
fn matches(entry: &Entry, search: &str) -> bool {
    let has = |text: &str| text.to_lowercase().contains(search);

    has(&entry.message) || has(&entry.target) || entry.details.values().any(|value| value_has(value, &has))
}

fn value_has(value: &Value, has: &impl Fn(&str) -> bool) -> bool {
    match value {
        Value::Object(fields) => fields.values().any(|value| value_has(value, has)),
        Value::Array(values) => values.iter().any(|value| value_has(value, has)),
        Value::String(text) => has(text),
        other => has(&other.to_string()),
    }
}

/// The requests of the development tools would hide the others, unless something went wrong.
fn is_noise(entry: &Entry) -> bool {
    let is_of_the_tools = entry
        .details
        .get("request")
        .and_then(|request| request["path"].as_str())
        .is_some_and(|path| path.starts_with("/_dev/"));

    is_of_the_tools && entry.level < Level::Warning
}

/// The log files, the newest first: their names have the date.
fn files(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files: Vec<_> = fs::read_dir(directory)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "log"))
        .collect();
    files.sort_unstable_by(|a, b| b.cmp(a));

    Ok(files)
}

fn tail(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let skipped = file.metadata()?.len().saturating_sub(TAIL);
    file.seek(SeekFrom::Start(skipped))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;

    // The first line may be cut: it isn't valid JSON, so it is left out like any other broken line...
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
