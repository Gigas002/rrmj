//! The frontend's errors and their exit codes (docs/PLAN.md, Interface).

use std::path::PathBuf;

use thiserror::Error;

#[cfg(test)]
mod tests;

/// What can go wrong.
#[derive(Debug, Error)]
pub enum AppError {
    /// The engine refused something.
    #[error("engine: {0}")]
    Engine(#[from] rrmj_core::Error),
    /// A use case failed: a recording or scenario couldn't be read or written.
    #[error(transparent)]
    App(#[from] rrmj_app::Error),
    /// The terminal failed.
    #[error("the terminal failed: {0}")]
    Terminal(#[from] std::io::Error),
    /// A file couldn't be read.
    #[error("cannot read {}: {source}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// A keybinds file is wrong.
    #[error("{}: {detail}", path.display())]
    Keybinds {
        /// The file.
        path: PathBuf,
        /// What is wrong, and where.
        detail: String,
    },
    /// A config file is wrong, or couldn't be written.
    #[error("{}: {detail}", path.display())]
    Config {
        /// The file.
        path: PathBuf,
        /// What is wrong, and where.
        detail: String,
    },
    /// The log file can't be opened.
    #[error("cannot open the log file {}: {source}", path.display())]
    LogFile {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// There is no assets folder.
    #[error("no assets folder at {}: name it with --assets DIR", .0.display())]
    NoAssets(PathBuf),
    /// An asset is wrong or can't be read.
    #[error(transparent)]
    Assets(rrmj_assets::Error),
    /// Standard input or output isn't a terminal.
    #[error("rrmj-ratatui needs a terminal")]
    NoTerminal,
}

impl AppError {
    /// The exit code: 2 for bad usage (a config or keybinds file that is wrong or can't be
    /// read, a log file that can't be opened, assets that are missing or wrong, no terminal), 1 for a failure.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Read { .. }
            | Self::Keybinds { .. }
            | Self::Config { .. }
            | Self::LogFile { .. }
            | Self::NoAssets(_)
            | Self::Assets(_)
            | Self::NoTerminal => 2,
            Self::Engine(_) | Self::App(_) | Self::Terminal(_) => 1,
        }
    }
}
