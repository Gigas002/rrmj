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
    /// An action needed a selected entry and there was none.
    #[error("no {0} selected")]
    NothingSelected(&'static str),
    /// Standard input or output isn't a terminal.
    #[error("rrmj-ratatui needs a terminal")]
    NoTerminal,
}

impl AppError {
    /// The exit code: 2 for bad usage (a config or keybinds file that is wrong or can't be
    /// read, no terminal), 1 for a failure.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Read { .. } | Self::Keybinds { .. } | Self::Config { .. } | Self::NoTerminal => 2,
            Self::Engine(_) | Self::App(_) | Self::Terminal(_) | Self::NothingSelected(_) => 1,
        }
    }
}
