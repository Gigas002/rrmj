//! The command line: parsed once, in `main`.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// The command line.
#[derive(Debug, Parser)]
#[command(
    name = "rrmj-assets",
    about = "Checks and ships rrmj's assets",
    version
)]
pub struct Cli {
    /// What to do.
    #[command(subcommand)]
    pub command: Command,
}

/// The commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Read every asset as the game would, and report everything that is wrong.
    Check {
        /// The assets folder.
        assets: PathBuf,
    },
    /// Check the assets, then copy the files the game reads into a new folder.
    Build {
        /// The assets folder.
        assets: PathBuf,
        /// The folder to write: empty, or not there yet.
        out: PathBuf,
    },
}
