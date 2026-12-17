//! `rrmj-ratatui`: riichi mahjong in a terminal.

mod app;
mod cli;
mod config;
mod error;
mod input;
mod logger;
mod paths;
mod settings;
mod ui;
mod utils;

use std::process::ExitCode;

use clap::Parser;

use crate::app::App;
use crate::cli::Cli;
use crate::error::AppError;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let settings = match settings::Settings::load(&cli, config::Locations::from_env()) {
        Ok(settings) => settings,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(1);
        }
    };

    logger::init(&settings);
    tracing::debug!(rules = ?settings.rules_config(), "initialized");

    let mut app = App::new(settings);
    match app.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(AppError::Terminal(err)) if err.kind() == std::io::ErrorKind::Interrupted => {
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}
