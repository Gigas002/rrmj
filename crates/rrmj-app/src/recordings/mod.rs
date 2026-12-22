//! Recordings on disk (docs/REPLAY.md): the JSON format with its migrations, and the
//! library of saves and replays in one directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

use rrmj_core::replay::{FORMAT_VERSION, GameRecording, GameStatus};

use crate::error::Error;
use crate::text;

#[cfg(test)]
mod tests;

/// The suffix every recording this crate names gets.
pub const EXTENSION: &str = "rrmj.json";

/// Parses a recording, migrating fields older versions wrote. `origin` names the text in
/// errors: its file, or `<text>`.
///
/// # Errors
///
/// [`Error::Format`] when the text is not JSON or not a recording.
pub fn from_json(text: &str, origin: &str) -> Result<GameRecording, Error> {
    let format = |err: serde_json::Error| Error::Format {
        origin: origin.to_owned(),
        detail: err.to_string(),
    };
    let mut value: serde_json::Value = serde_json::from_str(text).map_err(format)?;
    migrate(&mut value);
    serde_json::from_value(value).map_err(format)
}

/// The recording as pretty-printed JSON, in the current format.
///
/// # Errors
///
/// [`Error::Format`] if serialization fails (a map with non-string keys; never for a
/// recording the engine built).
pub fn to_json(recording: &GameRecording) -> Result<String, Error> {
    serde_json::to_string_pretty(recording).map_err(|err| Error::Format {
        origin: "<recording>".into(),
        detail: err.to_string(),
    })
}

/// Rewrites fields older versions wrote into the current format: the CI assertions moved
/// under `assertions`, and the version number. Renamed keys (`match_status` ...) are
/// aliases in the engine's types.
fn migrate(value: &mut serde_json::Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    if object.get("assertions").is_none() {
        let legal = object.remove("expected_legal_actions");
        let yaku = object.remove("expected_yaku");
        if legal.is_some() || yaku.is_some() {
            let mut assertions = serde_json::Map::new();
            if let Some(legal) = legal {
                assertions.insert("expected_legal_actions".into(), legal);
            }
            if let Some(yaku) = yaku {
                assertions.insert("expected_yaku".into(), yaku);
            }
            object.insert("assertions".into(), serde_json::Value::Object(assertions));
        }
    }
    if let Some(version) = object.get("format_version").and_then(|v| v.as_u64())
        && version < u64::from(FORMAT_VERSION)
    {
        object.insert("format_version".into(), FORMAT_VERSION.into());
    }
}

/// Reads and parses the recording at `path`.
///
/// # Errors
///
/// [`Error::Read`] when the file can't be read, [`Error::Format`] when it isn't a
/// recording.
pub fn read(path: &Path) -> Result<GameRecording, Error> {
    let text = fs::read_to_string(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;
    from_json(&text, &path.display().to_string())
}

/// Writes `recording` to `path`, creating its directory: to a sibling temporary file
/// first, then renamed over `path`, so a crash mid-write leaves the old file whole.
///
/// # Errors
///
/// [`Error::Write`] naming the directory or file that failed.
pub fn write(path: &Path, recording: &GameRecording) -> Result<(), Error> {
    write_text(path, &to_json(recording)?)
}

/// [`write()`] on a thread of its own, for a caller that must not wait. A failure is logged
/// as a warning, and joining the handle returns it.
///
/// # Errors
///
/// Serializing fails at once ([`to_json`]); the write's own error is the handle's.
pub fn write_in_background(
    path: PathBuf,
    recording: &GameRecording,
) -> Result<JoinHandle<Result<(), Error>>, Error> {
    let json = to_json(recording)?;
    Ok(thread::spawn(move || {
        let result = write_text(&path, &json);
        if let Err(err) = &result {
            tracing::warn!("background save failed: {err}");
        }
        result
    }))
}

fn write_text(path: &Path, text: &str) -> Result<(), Error> {
    let write_error = |path: &Path| {
        let path = path.to_path_buf();
        move |source| Error::Write { path, source }
    };
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(write_error(parent))?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, text).map_err(write_error(&tmp))?;
    fs::rename(&tmp, path).map_err(write_error(path))
}

/// `path` with the recording suffix when it has no `.json` one: what a typed export path
/// becomes.
pub fn with_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some_and(|ext| ext == "json") {
        return path;
    }
    path.with_extension(EXTENSION)
}

/// One recording in a library listing: what a menu shows about it, without its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingEntry {
    /// Its file.
    pub path: PathBuf,
    /// Its id: the recording's own, or else the file's stem.
    pub recording_id: String,
    /// Its title, or where in the match it was saved ([`text::recording_label`]).
    pub label: String,
    /// Where the match stands ([`text::recording_detail`]).
    pub detail: String,
}

impl RecordingEntry {
    /// The entry for `recording`, read from `path`.
    pub fn new(path: &Path, recording: &GameRecording) -> Self {
        let recording_id = recording.meta.recording_id.clone().unwrap_or_else(|| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
        Self {
            path: path.to_path_buf(),
            recording_id,
            label: text::recording_label(recording),
            detail: text::recording_detail(recording),
        }
    }
}

/// The directory saves and replays live in (`recordings_dir`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    dir: PathBuf,
}

impl Library {
    /// The library in `dir`; nothing is read or created yet.
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Its directory.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Where the recording with this id is saved: in this directory whatever the id holds
    /// (it comes from a file). Letters, digits, `-`, `_` and `.` are kept, any other
    /// character becomes `_`, leading dots go, and an id with nothing left is `recording`.
    pub fn path_for(&self, recording_id: &str) -> PathBuf {
        let name: String = recording_id
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let name = name.trim_start_matches('.');
        let name = if name.is_empty() { "recording" } else { name };
        self.dir.join(format!("{name}.{EXTENSION}"))
    }

    /// [`Library::path_for`], or when a file is already there, the same name with `-2`,
    /// `-3` ... added: where a new recording goes without replacing another.
    pub fn unused_path_for(&self, recording_id: &str) -> PathBuf {
        let first = self.path_for(recording_id);
        if !first.exists() {
            return first;
        }
        let stem = first
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(&format!(".{EXTENSION}")))
            .unwrap_or("recording")
            .to_owned();
        (2_u32..)
            .map(|n| self.dir.join(format!("{stem}-{n}.{EXTENSION}")))
            .find(|path| !path.exists())
            .unwrap_or(first)
    }

    /// The recordings with `status`, by title. A missing directory is an empty library; a
    /// file that isn't a recording is skipped with a warning, so one broken file never
    /// hides the others.
    ///
    /// # Errors
    ///
    /// [`Error::List`] when the directory exists but can't be read.
    pub fn list(&self, status: GameStatus) -> Result<Vec<RecordingEntry>, Error> {
        let list_error = |source| Error::List {
            path: self.dir.clone(),
            source,
        };
        let read_dir = match fs::read_dir(&self.dir) {
            Ok(dir) => dir,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(list_error(err)),
        };
        let mut entries = Vec::new();
        for entry in read_dir {
            let path = entry.map_err(list_error)?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            match read(&path) {
                Ok(recording) if recording.game_status == status => {
                    entries.push(RecordingEntry::new(&path, &recording));
                }
                Ok(_) => {}
                Err(err) => tracing::warn!("skipping recording: {err}"),
            }
        }
        entries.sort_by(|a, b| a.label.cmp(&b.label));
        Ok(entries)
    }
}
