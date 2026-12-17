//! `rrmj-ratatui` end to end: the real binary, with a cleared environment and a temporary
//! HOME. Its input and output are pipes here, never a terminal, so what is tested is
//! everything before the screen: the command line, the config and keybinds files, the exit
//! codes and what reaches stderr.

use std::path::Path;
use std::process::{Command, Output, Stdio};

/// Runs the binary with `args` in `home`, as HOME and working directory.
fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rrmj-ratatui"))
        .args(args)
        .env_clear()
        .env("HOME", home)
        .current_dir(home)
        .stdin(Stdio::null())
        .output()
        .expect("rrmj-ratatui runs")
}

fn stderr(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}

/// Writes `text` to `home/.config/rrmj/<name>`, the default location.
fn write_default(home: &Path, name: &str, text: &str) {
    let dir = home.join(".config/rrmj");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(name), text).unwrap();
}

#[test]
fn without_a_terminal_it_says_so_and_exits_2() {
    let home = tempfile::tempdir().unwrap();
    let o = run(home.path(), &[]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(stderr(&o), "error: rrmj-ratatui needs a terminal\n");
    assert!(o.stdout.is_empty());
}

#[test]
fn a_typo_in_the_default_config_names_the_file_line_and_key() {
    let home = tempfile::tempdir().unwrap();
    write_default(
        home.path(),
        "config.toml",
        "theme = \"default\"\npalette = \"x\"\n",
    );
    let o = run(home.path(), &[]);
    assert_eq!(o.status.code(), Some(2));
    let err = stderr(&o);
    assert!(err.starts_with("error: "), "{err}");
    assert!(
        err.contains(".config/rrmj/config.toml: line 2: unknown field `palette`"),
        "{err}"
    );
    assert_eq!(err.lines().count(), 1, "{err}");
}

#[test]
fn a_named_config_must_exist() {
    let home = tempfile::tempdir().unwrap();
    let o = run(home.path(), &["--config", "nope.toml"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).starts_with("error: cannot read nope.toml: "),
        "{}",
        stderr(&o)
    );
}

#[test]
fn no_config_skips_a_broken_default_file() {
    let home = tempfile::tempdir().unwrap();
    write_default(home.path(), "config.toml", "not toml at all");
    let o = run(home.path(), &["--no-config"]);
    assert_eq!(stderr(&o), "error: rrmj-ratatui needs a terminal\n");
}

#[test]
fn a_bad_keybinds_file_is_bad_usage() {
    let home = tempfile::tempdir().unwrap();
    write_default(home.path(), "keybinds.toml", "[table]\nfly = \"f\"\n");
    let o = run(home.path(), &[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("keybinds.toml: "), "{}", stderr(&o));
}

#[test]
fn bad_usage_exits_2_and_help_exits_0() {
    let home = tempfile::tempdir().unwrap();
    assert_eq!(run(home.path(), &["--nope"]).status.code(), Some(2));
    let help = run(home.path(), &["--help"]);
    assert_eq!(help.status.code(), Some(0));
    let text = String::from_utf8(help.stdout).unwrap();
    for flag in ["--config", "--no-config", "--keybinds", "--log-file"] {
        assert!(text.contains(flag), "{flag} in:\n{text}");
    }
}

#[test]
fn nothing_is_logged_to_the_terminal() {
    let home = tempfile::tempdir().unwrap();
    write_default(home.path(), "config.toml", "log_level = \"debug\"\n");
    let o = run(home.path(), &[]);
    assert_eq!(String::from_utf8(o.stdout.clone()).unwrap(), "");
    assert_eq!(stderr(&o), "error: rrmj-ratatui needs a terminal\n");
}

#[test]
fn the_log_goes_to_the_file_named() {
    let home = tempfile::tempdir().unwrap();
    write_default(home.path(), "config.toml", "log_level = \"debug\"\n");
    let o = run(home.path(), &["--log-file", "rrmj.log"]);
    assert_eq!(stderr(&o), "error: rrmj-ratatui needs a terminal\n");
    let log = std::fs::read_to_string(home.path().join("rrmj.log")).unwrap();
    assert!(log.contains("DEBUG") && log.contains("starting"), "{log}");
    assert!(!log.contains('\u{1b}'), "no colour codes in a file: {log}");
}

#[test]
fn a_log_file_that_cannot_be_opened_is_bad_usage() {
    let home = tempfile::tempdir().unwrap();
    let o = run(home.path(), &["--log-file", "no/such/dir/rrmj.log"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).starts_with("error: cannot open the log file no/such/dir/rrmj.log: "),
        "{}",
        stderr(&o)
    );
}

#[test]
fn version_exits_0_and_names_the_version() {
    let home = tempfile::tempdir().unwrap();
    let o = run(home.path(), &["--version"]);
    assert_eq!(o.status.code(), Some(0));
    let text = String::from_utf8(o.stdout).unwrap();
    assert_eq!(
        text,
        format!("rrmj-ratatui {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn the_example_config_and_keybinds_are_accepted() {
    let home = tempfile::tempdir().unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let config = examples.join("config.toml");
    let keybinds = examples.join("keybinds.toml");
    let o = run(
        home.path(),
        &[
            "--config",
            config.to_str().unwrap(),
            "--keybinds",
            keybinds.to_str().unwrap(),
        ],
    );
    // Both files load: only the missing terminal stops it.
    assert_eq!(stderr(&o), "error: rrmj-ratatui needs a terminal\n");
    assert_eq!(o.status.code(), Some(2));
}
