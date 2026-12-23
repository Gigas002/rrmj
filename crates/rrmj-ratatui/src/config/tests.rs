use std::path::Path;

use rrmj_core::ai::Difficulty;
use rrmj_core::rules::RulesProfileId;

use super::*;

fn parse(text: &str) -> Result<FileConfig, AppError> {
    FileConfig::parse(text, Path::new("/x/config.toml"))
}

#[test]
fn every_key_is_read() {
    let cfg = parse(
        r#"
theme = "high-contrast"
rules_profile = "standard"
default_difficulty = "hard"
human_seat = 2
cpu_step_delay_ms = 500
turn_timer_ms = 15000
response_timer_ms = 3000
recordings_dir = "/r"
scenarios_dir = "/s"
log_level = "debug"
log_file = "/l/rrmj.log"
"#,
    )
    .unwrap();
    assert_eq!(cfg.theme.as_deref(), Some("high-contrast"));
    assert_eq!(cfg.rules_profile, Some(RulesProfileId::Standard));
    assert_eq!(cfg.default_difficulty, Some(Difficulty::Hard));
    assert_eq!(cfg.human_seat, Some(2));
    assert_eq!(cfg.cpu_step_delay_ms, Some(500));
    assert_eq!(cfg.turn_timer_ms, Some(15_000));
    assert_eq!(cfg.response_timer_ms, Some(3000));
    assert_eq!(cfg.recordings_dir.as_deref(), Some(Path::new("/r")));
    assert_eq!(cfg.scenarios_dir.as_deref(), Some(Path::new("/s")));
    assert_eq!(cfg.log_level, Some(tracing::Level::DEBUG));
    assert_eq!(cfg.log_file.as_deref(), Some(Path::new("/l/rrmj.log")));
}

#[test]
fn an_empty_file_sets_nothing() {
    assert_eq!(parse("").unwrap(), FileConfig::default());
}

#[test]
fn the_keys_of_older_versions_still_read() {
    let cfg = parse("reaction_pass_delay_ms = 3000\nsaves_dir = \"/old\"").unwrap();
    assert_eq!(cfg.response_timer_ms, Some(3000));
    assert_eq!(cfg.recordings_dir.as_deref(), Some(Path::new("/old")));
}

#[test]
fn a_typo_is_an_error_that_names_the_key_the_line_and_the_file() {
    let err = parse("theme = \"default\"\nthem = \"default\"")
        .unwrap_err()
        .to_string();
    assert!(err.starts_with("/x/config.toml: line 2: "), "{err}");
    assert!(err.contains("unknown field `them`"), "{err}");
    assert!(!err.contains('\n'), "one line: {err}");
}

#[test]
fn values_out_of_range_name_their_key() {
    for (text, wanted) in [
        (
            r#"rules_profile = "mcr""#,
            "rules_profile: unknown rules profile",
        ),
        (
            r#"default_difficulty = "insane""#,
            "default_difficulty: unknown difficulty",
        ),
        ("human_seat = 4", "human_seat: 4 is not a seat"),
        ("human_seat = -1", "human_seat: -1 is not a seat"),
        (r#"log_level = "loud""#, "log_level: unknown level 'loud'"),
        ("turn_timer_ms = -5", "line 1"),
        (
            "turn_timer_ms = 14000",
            "turn_timer_ms: 14000 is not one of 0, 5000, 10000, 15000, 30000, 60000",
        ),
        ("cpu_step_delay_ms = 18446744073709551615", "line 1"),
        ("turn_timer_ms = \"slow\"", "line 1"),
    ] {
        let err = parse(text).unwrap_err().to_string();
        assert!(err.contains(wanted), "{text}: {err}");
    }
}

#[test]
fn loading_follows_the_command_line() {
    let dir = tempfile::tempdir().unwrap();
    let default = dir.path().join("config.toml");
    let named = dir.path().join("named.toml");

    let (path, file) = load(false, None, &default).unwrap();
    assert_eq!(path.as_deref(), Some(default.as_path()));
    assert_eq!(file, FileConfig::default(), "no default file: the defaults");

    std::fs::write(&default, "human_seat = 1").unwrap();
    assert_eq!(load(false, None, &default).unwrap().1.human_seat, Some(1));
    let (path, file) = load(true, None, &default).unwrap();
    assert_eq!((path, file), (None, FileConfig::default()), "--no-config");

    let err = load(false, Some(&named), &default).unwrap_err().to_string();
    assert!(
        err.starts_with("cannot read "),
        "a named file must exist: {err}"
    );
    assert!(err.contains("named.toml"), "{err}");
    std::fs::write(&named, "human_seat = 3").unwrap();
    let (path, file) = load(false, Some(&named), &default).unwrap();
    assert_eq!(path.as_deref(), Some(named.as_path()));
    assert_eq!(file.human_seat, Some(3));
}

#[test]
fn the_example_config_reads() {
    let text = include_str!("../../../../examples/config.toml");
    parse(text).unwrap();
}

#[test]
fn difficulties_parse_in_any_case() {
    assert_eq!(parse_difficulty("HARD"), Ok(Difficulty::Hard));
    assert!(
        parse_difficulty("insane")
            .unwrap_err()
            .contains("unknown difficulty")
    );
}
