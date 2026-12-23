//! The command line: parsed once, in `main`.

use std::path::PathBuf;

use clap::Parser;

#[cfg(test)]
mod tests;

/// The command line.
#[derive(Debug, Parser)]
#[command(name = "rrmj-ratatui", about = "Riichi mahjong in a terminal", version = rrmj_core::VERSION)]
pub struct Cli {
    /// The config file, which must exist [default: $XDG_CONFIG_HOME/rrmj/config.toml, if
    /// it exists].
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Use no config file: the built-in defaults, and the Settings screen saves nothing.
    #[arg(long, conflicts_with = "config")]
    pub no_config: bool,

    /// The assets folder: the game's texts [default: assets/ beside the program].
    #[arg(long, value_name = "DIR")]
    pub assets: Option<PathBuf>,

    /// The keybinds file, which must exist [default: $XDG_CONFIG_HOME/rrmj/keybinds.toml,
    /// if it exists].
    #[arg(long, value_name = "PATH")]
    pub keybinds: Option<PathBuf>,

    /// Append the log to this file [default: `log_file` in the config; no log without one].
    #[arg(long, value_name = "PATH")]
    pub log_file: Option<PathBuf>,
}
