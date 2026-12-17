use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("engine: {0}")]
    Engine(#[from] rrmj_core::Error),
    #[error(transparent)]
    App(#[from] rrmj_app::Error),
    #[error("terminal: {0}")]
    Terminal(#[from] std::io::Error),
    #[error("keybinds at {path}: {detail}")]
    Keybinds { path: PathBuf, detail: String },
    #[error("config at {path}: {detail}")]
    Config { path: PathBuf, detail: String },
}
