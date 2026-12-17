//! The frontend's errors and their exit codes (docs/PLAN.md, Interface).

use std::path::PathBuf;

use thiserror::Error;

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
}
