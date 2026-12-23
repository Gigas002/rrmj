//! End-to-end integration tests of the `rrmj-bevy` binary (CLI flags, config/assets/pack
//! error paths, exit codes) in an isolated temp HOME with cleared environment.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_rrmj-bevy")
}

fn repo_assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn run(home: &std::path::Path, args: &[&str]) -> Output {
    Command::new(binary())
        .env_clear()
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .args(args)
        .output()
        .expect("run rrmj-bevy")
}

#[test]
fn help_and_version_exit_0() {
    let dir = tempfile::tempdir().unwrap();
    let help = run(dir.path(), &["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&help.stdout).contains("--pack"));

    let version = run(dir.path(), &["--version"]);
    assert_eq!(version.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&version.stdout).contains(rrmj_core::VERSION));
}

#[test]
fn bad_usage_and_missing_assets_or_pack_exit_2() {
    let dir = tempfile::tempdir().unwrap();

    let bad_flag = run(dir.path(), &["--does-not-exist"]);
    assert_eq!(bad_flag.status.code(), Some(2));

    let missing_assets = run(
        dir.path(),
        &[
            "--no-config",
            "--assets",
            &dir.path().join("nope").to_string_lossy(),
        ],
    );
    assert_eq!(missing_assets.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&missing_assets.stderr).contains("no assets folder"),
        "{}",
        String::from_utf8_lossy(&missing_assets.stderr)
    );

    let missing_pack = run(
        dir.path(),
        &[
            "--no-config",
            "--assets",
            &repo_assets().to_string_lossy(),
            "--pack",
            "missing-pack-xyz",
        ],
    );
    assert_eq!(missing_pack.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&missing_pack.stderr).contains("missing-pack-xyz"),
        "{}",
        String::from_utf8_lossy(&missing_pack.stderr)
    );
}

#[test]
fn bad_config_names_file_line_and_key_and_exits_2() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("bad.toml");
    fs::write(&cfg, "human_seat = 0\nunknown_setting = true\n").unwrap();
    let out = run(
        dir.path(),
        &[
            "--config",
            &cfg.to_string_lossy(),
            "--assets",
            &repo_assets().to_string_lossy(),
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("bad.toml"), "{stderr}");
    assert!(stderr.contains("line 2"), "{stderr}");
    assert!(stderr.contains("unknown_setting"), "{stderr}");
}

#[test]
fn unwritable_log_file_exits_2() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(
        dir.path(),
        &[
            "--no-config",
            "--assets",
            &repo_assets().to_string_lossy(),
            "--log-file",
            &dir.path().join("no-such-dir/bevy.log").to_string_lossy(),
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("bevy.log"));
}
