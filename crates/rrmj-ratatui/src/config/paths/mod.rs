//! Where files live by default: `$XDG_CONFIG_HOME/rrmj` (or `~/.config/rrmj`) and
//! `$XDG_DATA_HOME/rrmj` (or `~/.local/share/rrmj`), shared by every rrmj frontend.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// The default locations, found once from the environment in `main` and passed down, so
/// nothing below reads `HOME` or `XDG_*` and tests point them into a temp dir.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Locations {
    /// `config.toml`.
    pub config: PathBuf,
    /// `keybinds.toml`.
    pub keybinds: PathBuf,
    /// Recordings, unless `recordings_dir` says otherwise.
    pub recordings: PathBuf,
    /// Scenario packs, unless `scenarios_dir` says otherwise.
    pub scenarios: PathBuf,
    /// The home directory a typed `~` stands for; `None` when `HOME` isn't set.
    pub home: Option<PathBuf>,
}

impl Locations {
    /// The locations under `config_dir` and `data_dir` (each `…/rrmj`).
    pub fn in_dirs(config_dir: &Path, data_dir: &Path) -> Self {
        Self {
            config: config_dir.join("config.toml"),
            keybinds: config_dir.join("keybinds.toml"),
            recordings: data_dir.join("recordings"),
            scenarios: data_dir.join("scenarios"),
            home: None,
        }
    }

    /// The locations under `$XDG_CONFIG_HOME/rrmj` (or `~/.config/rrmj`) and
    /// `$XDG_DATA_HOME/rrmj` (or `~/.local/share/rrmj`).
    pub fn from_env() -> Self {
        Self {
            home: std::env::var_os("HOME").map(PathBuf::from),
            ..Self::in_dirs(&config_dir(), &data_dir())
        }
    }
}

/// `$XDG_CONFIG_HOME/rrmj` or `~/.config/rrmj`.
fn config_dir() -> PathBuf {
    base_dir(std::env::var_os("XDG_CONFIG_HOME"), || {
        home().join(".config")
    })
}

/// `$XDG_DATA_HOME/rrmj` or `~/.local/share/rrmj`.
fn data_dir() -> PathBuf {
    base_dir(std::env::var_os("XDG_DATA_HOME"), || {
        home().join(".local").join("share")
    })
}

/// `rrmj` in the directory a variable names, or else in `default`. The XDG specification
/// has an empty or relative value ignored: it would move with the working directory.
fn base_dir(named: Option<OsString>, default: impl FnOnce() -> PathBuf) -> PathBuf {
    named
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .unwrap_or_else(default)
        .join("rrmj")
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from)
}
