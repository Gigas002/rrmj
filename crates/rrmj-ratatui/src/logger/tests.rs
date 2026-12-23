use std::io::Write;

use super::*;

#[test]
fn without_a_log_file_there_is_no_log() {
    assert!(open(&Settings::default()).unwrap().is_none());
}

#[test]
fn the_log_file_is_created_then_appended_to() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rrmj.log");
    let settings = Settings {
        log_file: Some(path.clone()),
        ..Settings::default()
    };
    open(&settings)
        .unwrap()
        .unwrap()
        .write_all(b"one\n")
        .unwrap();
    open(&settings)
        .unwrap()
        .unwrap()
        .write_all(b"two\n")
        .unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "one\ntwo\n");
}

#[test]
fn a_log_file_that_cannot_be_opened_names_itself() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing-dir/rrmj.log");
    let settings = Settings {
        log_file: Some(path.clone()),
        ..Settings::default()
    };
    let err = open(&settings).unwrap_err();
    assert_eq!(err.exit_code(), 2);
    let text = err.to_string();
    assert!(text.starts_with("cannot open the log file "), "{text}");
    assert!(text.contains("missing-dir/rrmj.log"), "{text}");
}
