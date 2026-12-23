//! Frontend errors and exit codes (docs/ARCHITECTURE.md §4.3, §6).

#[cfg(test)]
mod tests;

use std::path::PathBuf;

use thiserror::Error;

/// Errors returned by `rrmj-bevy`.
#[derive(Debug, Error)]
pub enum AppError {
    /// The rules engine rejected an operation.
    #[error("engine: {0}")]
    Engine(#[from] rrmj_core::Error),
    /// A use-case I/O operation failed.
    #[error(transparent)]
    App(#[from] rrmj_app::Error),
    /// A file could not be read.
    #[error("cannot read {}: {source}", path.display())]
    Read {
        /// Path that failed.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// A config file failed to parse, validate, or write.
    #[error("{}: {detail}", path.display())]
    Config {
        /// Config path.
        path: PathBuf,
        /// Failure detail.
        detail: String,
    },
    /// The log file could not be opened.
    #[error("cannot open the log file {}: {source}", path.display())]
    LogFile {
        /// Log file path.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The assets folder could not be found.
    #[error("no assets folder at {}: name it with --assets DIR", .0.display())]
    NoAssets(PathBuf),
    /// An asset failed to load or validate.
    #[error(transparent)]
    Assets(rrmj_assets::Error),
    /// Media or an asset pack failed to load.
    #[error(transparent)]
    Media(#[from] rrmj_bevy_infra::Error),
    /// Bevy exited with an error status.
    #[error("Bevy exited with an error")]
    GuiExit,
}

impl AppError {
    /// Exit code: `2` for bad usage/config/assets/pack/log-file, `1` for runtime failure.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Read { .. }
            | Self::Config { .. }
            | Self::LogFile { .. }
            | Self::NoAssets(_)
            | Self::Assets(_)
            | Self::Media(_) => 2,
            Self::Engine(_) | Self::App(_) | Self::GuiExit => 1,
        }
    }
}
