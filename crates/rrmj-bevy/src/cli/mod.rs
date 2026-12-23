//! Command-line arguments for `rrmj-bevy`, parsed once in `lib::run`.

#[cfg(test)]
mod tests;

use std::path::PathBuf;

use clap::Parser;

/// Command-line flags for `rrmj-bevy`.
#[derive(Debug, Default, Parser)]
#[command(
    name = "rrmj-bevy",
    about = "Riichi mahjong in a Bevy GUI",
    version = rrmj_core::VERSION
)]
pub struct Cli {
    /// Config file, which must exist [default: $XDG_CONFIG_HOME/rrmj/config.toml if present].
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Ignore config files: use built-in defaults and save nothing from Settings.
    #[arg(long, conflicts_with = "config")]
    pub no_config: bool,

    /// Assets folder (locales, cheatsheet, media) [default: assets/ beside the program].
    #[arg(long, value_name = "DIR")]
    pub assets: Option<PathBuf>,

    /// Optional user asset pack (folder name under packs/ or explicit path containing pack.toml).
    #[arg(long, value_name = "NAME|PATH")]
    pub pack: Option<String>,

    /// Append logs to this file [default: `log_file` in config; no log without one].
    #[arg(long, value_name = "PATH")]
    pub log_file: Option<PathBuf>,
}
