use std::io;

use super::*;

#[test]
fn no_terminal_and_bad_files_are_bad_usage() {
    assert_eq!(AppError::NoTerminal.exit_code(), 2);
    assert_eq!(
        AppError::NoTerminal.to_string(),
        "rrmj-ratatui needs a terminal"
    );
    let config = AppError::Config {
        path: PathBuf::from("/c/config.toml"),
        detail: "line 2: unknown field `them`".into(),
    };
    assert_eq!(config.exit_code(), 2);
    assert_eq!(
        config.to_string(),
        "/c/config.toml: line 2: unknown field `them`"
    );
    let read = AppError::Read {
        path: PathBuf::from("/c/keys.toml"),
        source: io::Error::from(io::ErrorKind::NotFound),
    };
    assert_eq!(read.exit_code(), 2);
    assert!(read.to_string().starts_with("cannot read /c/keys.toml: "));
}

#[test]
fn a_terminal_failure_says_what_failed() {
    let err = AppError::from(io::Error::other("gone"));
    assert_eq!(err.exit_code(), 1);
    assert_eq!(err.to_string(), "the terminal failed: gone");
}
