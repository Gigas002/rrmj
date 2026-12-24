//! The Bevy GUI frontend for `rrmj` (Traditional Riichi Parlour).
//!
//! Shares `rrmj-app` use cases, `~/.config/rrmj/config.toml`, and `~/.local/share/rrmj/`
//! with `rrmj-ratatui`.

pub mod app;
pub mod cli;
pub mod config;
pub mod error;
pub mod logger;
pub mod screens;
pub mod settings;

use clap::Parser;

use crate::cli::Cli;
use crate::config::Locations;
use crate::error::AppError;
use crate::settings::Settings;

/// Parses the command line, resolves settings, installs logging, loads assets, and launches
/// the Bevy GUI.
///
/// # Errors
///
/// Returns [`AppError`] for bad config, missing/invalid assets or pack, log failure, or
/// window/engine failure.
pub fn run() -> Result<(), AppError> {
    let cli = Cli::parse();
    let settings = Settings::load(&cli, Locations::from_env())?;
    logger::init(&settings)?;
    app::run(settings)
}

/// Launches a standalone menu and tile-showcase preview using the repository's `assets/`
/// folder without reading or writing user configuration or saves.
///
/// # Errors
///
/// Returns [`AppError`] if the repository assets folder cannot be read.
pub fn preview() -> Result<(), AppError> {
    app::run_preview()
}
