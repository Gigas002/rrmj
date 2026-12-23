use super::*;

#[test]
fn unknown_key_in_shared_config_names_file_and_line() {
    let err = FileConfig::parse("human_seat = 0\nbogus = 1\n", Path::new("config.toml"))
        .unwrap_err()
        .to_string();
    assert!(err.contains("config.toml"), "{err}");
    assert!(err.contains("line 2"), "{err}");
    assert!(err.contains("bogus"), "{err}");
}

#[test]
fn gui_config_rejects_unknown_fields() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bevy.toml");
    fs::write(&path, "pack = \"sakura\"\nunknown = true\n").unwrap();
    let err = GuiConfig::read_optional(&path).unwrap_err();
    assert_eq!(err.exit_code(), 2);
    assert!(err.to_string().contains("bevy.toml"));
}

#[test]
fn legacy_keys_still_deserialize() {
    let parsed = FileConfig::parse(
        "saves_dir = \"/tmp/rec\"\nreaction_pass_delay_ms = 5000\n",
        Path::new("config.toml"),
    )
    .unwrap();
    assert_eq!(parsed.recordings_dir, Some(PathBuf::from("/tmp/rec")));
    assert_eq!(parsed.response_timer_ms, Some(5000));
}
