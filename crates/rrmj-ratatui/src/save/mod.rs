#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;

use rrmj_core::replay::{GameRecording, GameStatus};

use crate::error::AppError;

/// Client-owned directory for game saves and replays (`game_status` filters menus).
#[derive(Debug, Clone)]
pub struct SavePaths {
    pub recordings_dir: PathBuf,
}

impl SavePaths {
    pub fn ensure_dir(&self) -> Result<(), AppError> {
        fs::create_dir_all(&self.recordings_dir).map_err(AppError::Terminal)
    }

    pub fn recording_path(&self, recording_id: &str) -> PathBuf {
        self.recordings_dir
            .join(format!("{recording_id}.rrmj.json"))
    }
}

/// One entry in the Load game or Replays list.
#[derive(Debug, Clone)]
pub struct RecordingEntry {
    pub path: PathBuf,
    pub recording_id: String,
    pub label: String,
    pub detail: String,
}

pub fn list_in_progress(paths: &SavePaths) -> Result<Vec<RecordingEntry>, AppError> {
    list_by_status(paths, GameStatus::InProgress)
}

pub fn list_finished(paths: &SavePaths) -> Result<Vec<RecordingEntry>, AppError> {
    list_by_status(paths, GameStatus::Finished)
}

fn list_by_status(paths: &SavePaths, status: GameStatus) -> Result<Vec<RecordingEntry>, AppError> {
    paths.ensure_dir()?;
    let mut entries = Vec::new();

    let read_dir = match fs::read_dir(&paths.recordings_dir) {
        Ok(dir) => dir,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(entries),
        Err(err) => return Err(AppError::Terminal(err)),
    };

    for entry in read_dir {
        let entry = entry.map_err(AppError::Terminal)?;
        let path = entry.path();
        if !path.extension().is_some_and(|ext| ext == "json") {
            continue;
        }
        // One unreadable file (truncated, hand-edited, not a recording) must
        // not hide the others or break the menu.
        match parse_recording_entry(&path, status) {
            Ok(Some(item)) => entries.push(item),
            Ok(None) => {}
            Err(err) => tracing::warn!("skipping recording {}: {err}", path.display()),
        }
    }

    entries.sort_by(|a, b| a.label.cmp(&b.label));
    Ok(entries)
}

fn parse_recording_entry(
    path: &Path,
    status: GameStatus,
) -> Result<Option<RecordingEntry>, AppError> {
    let text = fs::read_to_string(path).map_err(AppError::Terminal)?;
    let recording = GameRecording::from_json(&text).map_err(AppError::Engine)?;
    if recording.game_status != status {
        return Ok(None);
    }

    let recording_id = recording
        .meta
        .recording_id
        .clone()
        .unwrap_or_else(|| path.file_stem().unwrap().to_string_lossy().into_owned());

    let label = recording.meta.title.clone().unwrap_or_else(|| {
        format!(
            "Round {} · kyoku {}",
            recording.round_wind.as_str(),
            recording.kyoku
        )
    });

    let detail = if status == GameStatus::Finished {
        format!(
            "{} hands · final {:?}",
            recording.hand_index, recording.scores
        )
    } else {
        format!(
            "East seat {} · honba {} · scores {:?}",
            recording.dealer, recording.honba, recording.scores
        )
    };

    Ok(Some(RecordingEntry {
        path: path.to_path_buf(),
        recording_id,
        label,
        detail,
    }))
}

pub fn read_recording(path: &Path) -> Result<GameRecording, AppError> {
    let text = fs::read_to_string(path).map_err(AppError::Terminal)?;
    GameRecording::from_json(&text).map_err(AppError::Engine)
}

/// Expand a leading `~` to the user's home directory.
pub fn resolve_user_path(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/")
        && let Some(home) = home_dir()
    {
        return home.join(rest);
    }
    if path == "~" {
        return home_dir().unwrap_or_else(|| PathBuf::from(path));
    }
    PathBuf::from(path)
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Ensure manual exports use the `*.rrmj.json` suffix when omitted.
pub fn ensure_recording_extension(path: PathBuf) -> PathBuf {
    let lossy = path.to_string_lossy();
    if lossy.ends_with(".rrmj.json") {
        return path;
    }
    if path.extension().is_some_and(|ext| ext == "json") {
        return path;
    }
    path.with_extension("rrmj.json")
}

/// Write a recording synchronously (pause-menu save).
pub fn write_recording(path: &Path, recording: &GameRecording) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(AppError::Terminal)?;
    }
    let json = recording.to_json().map_err(AppError::Engine)?;
    write_atomic(path, json.as_bytes()).map_err(AppError::Terminal)
}

/// Write to a sibling temporary file, then rename over `path`, so a crash or
/// quit mid-write never leaves a truncated save (the old file stays intact).
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

/// Write a recording without blocking the UI thread (match-end replay promotion).
pub fn write_recording_async(path: PathBuf, recording: GameRecording) {
    let json = match recording.to_json() {
        Ok(text) => text,
        Err(err) => {
            tracing::warn!("recording serialize failed: {err}");
            return;
        }
    };

    thread::spawn(move || {
        if let Some(parent) = path.parent()
            && let Err(err) = fs::create_dir_all(parent)
        {
            tracing::warn!("create recordings dir {}: {err}", parent.display());
            return;
        }
        if let Err(err) = write_atomic(&path, json.as_bytes()) {
            tracing::warn!("write recording {}: {err}", path.display());
        }
    });
}

pub fn unix_timestamp_string() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into())
}
