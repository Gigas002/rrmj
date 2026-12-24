use super::*;

#[test]
fn without_log_file_nothing_is_opened() {
    let settings = Settings::default();
    assert!(open(&settings).unwrap().is_none());
}

#[test]
fn missing_parent_directory_names_log_file() {
    let dir = tempfile::tempdir().unwrap();
    let settings = Settings {
        log_file: Some(dir.path().join("missing/bevy.log")),
        ..Settings::default()
    };
    let err = open(&settings).unwrap_err();
    assert_eq!(err.exit_code(), 2);
    assert!(err.to_string().contains("bevy.log"));
}
