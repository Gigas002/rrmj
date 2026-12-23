//! `rrmj-ratatui`: riichi mahjong in a terminal. Parses the command line, resolves the
//! settings, starts logging, loads the assets, hands over to [`app::run`] and turns the outcome
//! into an exit code (docs/ARCHITECTURE.md §1.2); everything else is in modules.

mod app;
mod assets;
mod cli;
mod config;
mod error;
mod logger;
mod paths;
mod screens;
mod settings;
#[cfg(test)]
mod testing;
mod ui;
mod utils;
mod widgets;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::Cli;
use crate::config::Locations;
use crate::error::AppError;
use crate::settings::Settings;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let outcome = Settings::load(&cli, Locations::from_env()).and_then(|settings| {
        logger::init(&settings)?;
        let cheatsheet = assets::load(&settings)?;
        app::run(settings, &cheatsheet)
    });
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => fail(&err),
    }
}

/// Prints `err` as one line and returns its exit code.
fn fail(err: &AppError) -> ExitCode {
    eprintln!("error: {err}");
    err.exit_code().into()
}
