//! The tool `rrmj-assets` end to end, on folders of its own.
#![cfg(feature = "tool")]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rrmj-assets"))
        .args(args)
        .env_clear()
        .output()
        .expect("rrmj-assets runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn check_and_build() {
    let dir = tempfile::tempdir().unwrap();
    let assets = dir.path().join("assets");
    for (language, texts) in [("en", "ok = OK\nback = Back\n"), ("de", "ok = Gut\n")] {
        let folder = assets.join("locales").join(language);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.ftl"), texts).unwrap();
    }
    fs::create_dir(assets.join("cheatsheet")).unwrap();
    let sheet = "title = \"T\"\nfooter = \"F\"\nsection = []\n";
    fs::write(assets.join("cheatsheet/en.toml"), sheet).unwrap();
    let report =
        "en: 2 of 2 texts\nde: 1 of 2 texts, not translated: back, cheatsheet in English\n";
    let checked = run(&["check".as_ref(), &assets]);
    assert_eq!(text(&checked.stdout), report);
    assert_eq!(checked.status.code(), Some(0));

    let out = dir.path().join("out");
    let built = run(&["build".as_ref(), &assets, &out]);
    assert_eq!(text(&built.stdout), report);
    assert_eq!(built.status.code(), Some(0));
    let shipped = fs::read_to_string(out.join("locales/de/a.ftl")).unwrap();
    assert_eq!(shipped, "ok = Gut\n");
    let again = run(&["build".as_ref(), &assets, &out]);
    assert_eq!(again.status.code(), Some(1));
    assert!(text(&again.stderr).contains("is not empty"));
}

#[test]
fn an_error_a_line_and_exit_1() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("nope");
    let o = run(&["check".as_ref(), &missing]);
    assert_eq!(o.status.code(), Some(1));
    let expected = format!("error: no assets folder at {}\n", missing.display());
    assert_eq!(text(&o.stderr), expected);
    assert_eq!(run(&["--nope".as_ref()]).status.code(), Some(2));
}
