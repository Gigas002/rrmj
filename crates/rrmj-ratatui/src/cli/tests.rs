use std::path::Path;

use clap::Parser;

use super::Cli;

#[test]
fn parses_without_args() {
    let cli = Cli::try_parse_from(["rrmj-ratatui"]).unwrap();
    assert!(cli.config.is_none());
    assert!(!cli.no_config);
    assert!(cli.keybinds.is_none());
}

#[test]
fn parses_config_and_keybinds_paths() {
    let cli = Cli::try_parse_from([
        "rrmj-ratatui",
        "--config",
        "/c/config.toml",
        "--keybinds",
        "/c/keybinds.toml",
    ])
    .unwrap();
    assert_eq!(cli.config.as_deref(), Some(Path::new("/c/config.toml")));
    assert_eq!(cli.keybinds.as_deref(), Some(Path::new("/c/keybinds.toml")));
}

#[test]
fn no_config_excludes_a_config_path() {
    assert!(
        Cli::try_parse_from(["rrmj-ratatui", "--no-config"])
            .unwrap()
            .no_config
    );
    assert!(Cli::try_parse_from(["rrmj-ratatui", "--no-config", "--config", "x"]).is_err());
}

#[test]
fn parses_a_log_file() {
    let cli = Cli::try_parse_from(["rrmj-ratatui", "--log-file", "/l/rrmj.log"]).unwrap();
    assert_eq!(cli.log_file.as_deref(), Some(Path::new("/l/rrmj.log")));
}
