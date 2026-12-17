//! Scenario packs: recordings a player starts from (docs/REPLAY.md), listed from a
//! directory, filtered by tag, loaded from anywhere, imported into the directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rrmj_core::replay::GameRecording;

use crate::error::Error;
use crate::recordings;

#[cfg(test)]
mod tests;

/// One scenario in a listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioEntry {
    /// Its file.
    pub path: PathBuf,
    /// Its file's stem.
    pub id: String,
    /// Its title, or else its id.
    pub title: String,
    /// Its description; empty when it has none.
    pub description: String,
    /// Its tags, as written.
    pub tags: Vec<String>,
}

impl ScenarioEntry {
    /// The entry for `recording`, read from `path`.
    pub fn new(path: PathBuf, recording: &GameRecording) -> Self {
        let id = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self {
            title: recording.meta.title.clone().unwrap_or_else(|| id.clone()),
            description: recording.meta.description.clone().unwrap_or_default(),
            tags: recording.meta.tags.clone(),
            id,
            path,
        }
    }
}

/// The scenarios in `dir`, by first tag, then title, then id. A missing directory has
/// none; a file that isn't a recording is skipped with a warning.
///
/// # Errors
///
/// [`Error::List`] when the directory exists but can't be read.
pub fn list(dir: &Path) -> Result<Vec<ScenarioEntry>, Error> {
    let list_error = |source| Error::List {
        path: dir.to_path_buf(),
        source,
    };
    let read_dir = match fs::read_dir(dir) {
        Ok(read_dir) => read_dir,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(list_error(err)),
    };
    let mut entries = Vec::new();
    for entry in read_dir {
        let path = entry.map_err(list_error)?.path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        match recordings::read(&path) {
            Ok(recording) => entries.push(ScenarioEntry::new(path, &recording)),
            Err(err) => tracing::warn!("skipping scenario: {err}"),
        }
    }
    entries.sort_by(|a, b| {
        let first_tag = |entry: &ScenarioEntry| entry.tags.first().cloned().unwrap_or_default();
        first_tag(a)
            .cmp(&first_tag(b))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(entries)
}

/// Loads and validates the scenario at `path`; a path without an extension that names no
/// file is tried with `.json`.
///
/// # Errors
///
/// [`Error::Read`] or [`Error::Format`] from reading it, [`Error::Engine`] when the engine
/// rejects it.
pub fn load(path: &Path) -> Result<(ScenarioEntry, GameRecording), Error> {
    let path = if !path.is_file() && path.extension().is_none() {
        let with_json = path.with_extension("json");
        if with_json.is_file() {
            with_json
        } else {
            path.to_path_buf()
        }
    } else {
        path.to_path_buf()
    };
    let recording = recordings::read(&path)?;
    recording.validate().map_err(|source| Error::Engine {
        origin: path.display().to_string(),
        source,
    })?;
    Ok((ScenarioEntry::new(path, &recording), recording))
}

/// Copies `source` into `dir` so it lists there from now on, and returns where it is. A
/// file already in `dir` stays put; a name taken by different content gets a `-2`, `-3`
/// ... suffix; the same content under the same name is not copied twice.
///
/// # Errors
///
/// [`Error::Read`] for the source, [`Error::Write`] for the directory or the copy.
pub fn import(dir: &Path, source: &Path) -> Result<PathBuf, Error> {
    if source.parent().is_some_and(|parent| {
        parent.exists() && fs::canonicalize(parent).ok() == fs::canonicalize(dir).ok()
    }) {
        return Ok(source.to_path_buf());
    }
    fs::create_dir_all(dir).map_err(|source| Error::Write {
        path: dir.to_path_buf(),
        source,
    })?;
    let bytes = fs::read(source).map_err(|err| Error::Read {
        path: source.to_path_buf(),
        source: err,
    })?;
    let name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "scenario.json".into());
    let (stem, ext) = match name.find('.') {
        Some(dot) => (&name[..dot], &name[dot..]),
        None => (name.as_str(), ".json"),
    };
    let mut n = 1_u32;
    loop {
        let candidate = if n == 1 {
            dir.join(format!("{stem}{ext}"))
        } else {
            dir.join(format!("{stem}-{n}{ext}"))
        };
        match fs::read(&candidate) {
            Ok(existing) if existing == bytes => return Ok(candidate),
            Ok(_) => n += 1,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                fs::write(&candidate, &bytes).map_err(|source| Error::Write {
                    path: candidate.clone(),
                    source,
                })?;
                return Ok(candidate);
            }
            Err(source) => {
                return Err(Error::Read {
                    path: candidate,
                    source,
                });
            }
        }
    }
}

/// Every tag in `entries`, sorted, once each.
pub fn all_tags(entries: &[ScenarioEntry]) -> Vec<String> {
    let mut tags: Vec<String> = entries
        .iter()
        .flat_map(|e| e.tags.iter().cloned())
        .collect();
    tags.sort();
    tags.dedup();
    tags
}

/// The entries tagged `tag`; all of them when `tag` is `None`.
pub fn filter_by_tag<'a>(
    entries: &'a [ScenarioEntry],
    tag: Option<&str>,
) -> Vec<&'a ScenarioEntry> {
    entries
        .iter()
        .filter(|entry| tag.is_none_or(|tag| entry.tags.iter().any(|t| t == tag)))
        .collect()
}
