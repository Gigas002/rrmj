use std::path::{Path, PathBuf};

use clap::Parser;
use rrmj_app::prefs::{DEFAULT_CPU_MS, DEFAULT_RESPONSE_MS, DEFAULT_TURN_MS};
use rrmj_core::ai::Difficulty;
use rrmj_core::rules::RulesProfileId;

use super::*;

/// The default locations under a temp dir: `config/` and `data/`.
fn locations(dir: &Path) -> Locations {
    Locations::in_dirs(&dir.join("config"), &dir.join("data"))
}

fn cli(args: &[&str]) -> Cli {
    Cli::try_parse_from(std::iter::once("rrmj-ratatui").chain(args.iter().copied())).unwrap()
}

fn no_sources() -> Sources {
    Sources {
        config_path: None,
        keybinds_path: PathBuf::new(),
        keybinds: Keybinds::default_map(),
        locations: Locations::default(),
    }
}

#[test]
fn default_settings_values() {
    let settings = Settings::default();
    assert_eq!(settings.language, "en");
    assert_eq!(settings.assets, None, "those beside the program");
    assert_eq!(settings.theme, "default");
    assert_eq!(settings.rules_profile, RulesProfileId::Standard);
    assert_eq!(settings.rules_config().profile, RulesProfileId::Standard);
    assert_eq!(settings.default_difficulty, Difficulty::Medium);
    assert_eq!(settings.human_seat, 0);
    assert_eq!(settings.cpu_step_delay_ms, DEFAULT_CPU_MS);
    assert_eq!(settings.turn_timer_ms, DEFAULT_TURN_MS);
    assert_eq!(settings.response_timer_ms, DEFAULT_RESPONSE_MS);
    assert_eq!(settings.log_level, tracing::Level::INFO);
    assert_eq!(settings.log_file, None, "no log by default");
    assert_eq!(settings.config_path, None, "the defaults save nowhere");
}

#[test]
fn the_example_config_is_the_defaults() {
    let text = include_str!("../../../../examples/config.toml");
    let file = FileConfig::parse(text, Path::new("examples/config.toml")).unwrap();
    assert_eq!(
        Settings::resolve(&cli(&[]), &file, no_sources()).unwrap(),
        Settings::default()
    );
}

#[test]
fn without_files_the_defaults_and_the_default_locations() {
    let dir = tempfile::tempdir().unwrap();
    let settings = Settings::load(&cli(&[]), locations(dir.path())).unwrap();
    assert_eq!(
        settings.config_path,
        Some(dir.path().join("config/config.toml"))
    );
    assert_eq!(
        settings.keybinds_path,
        dir.path().join("config/keybinds.toml")
    );
    assert_eq!(
        settings.resolved_recordings_dir(),
        dir.path().join("data/recordings")
    );
    assert_eq!(
        settings.resolved_scenarios_dir(),
        dir.path().join("data/scenarios")
    );
    assert_eq!(settings.theme, "default");
    assert_eq!(settings.keybinds, Keybinds::default_map());
}

#[test]
fn a_config_key_overrides_its_default() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mine.toml");
    std::fs::write(
        &path,
        r#"
theme = "high-contrast"
default_difficulty = "hard"
human_seat = 2
cpu_step_delay_ms = 500
turn_timer_ms = 15000
response_timer_ms = 3000
recordings_dir = "/r"
log_level = "debug"
"#,
    )
    .unwrap();
    let settings = Settings::load(
        &cli(&["--config", path.to_str().unwrap()]),
        locations(dir.path()),
    )
    .unwrap();
    assert_eq!(settings.config_path.as_deref(), Some(path.as_path()));
    assert_eq!(settings.theme, "high-contrast");
    assert_eq!(settings.default_difficulty, Difficulty::Hard);
    assert_eq!(settings.human_seat, 2);
    assert_eq!(settings.cpu_step_delay_ms, 500);
    assert_eq!(settings.turn_timer_ms, 15_000);
    assert_eq!(settings.response_timer_ms, 3000);
    assert_eq!(settings.resolved_recordings_dir(), Path::new("/r"));
    assert_eq!(settings.log_level, tracing::Level::DEBUG);
    assert_eq!(
        settings.rules_profile,
        RulesProfileId::Standard,
        "unset: the default"
    );
}

#[test]
fn no_config_ignores_the_file_and_saves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let locations = locations(dir.path());
    std::fs::create_dir_all(dir.path().join("config")).unwrap();
    std::fs::write(&locations.config, "theme = \"high-contrast\"").unwrap();
    let settings = Settings::load(&cli(&["--no-config"]), locations.clone()).unwrap();
    assert_eq!(settings.theme, "default");
    assert_eq!(settings.config_path, None);
    let settings = Settings {
        theme: "default".into(),
        ..settings
    };
    settings.save_config().unwrap();
    let kept = std::fs::read_to_string(&locations.config).unwrap();
    assert_eq!(kept, "theme = \"high-contrast\"");
}

#[test]
fn a_named_keybinds_file_must_exist() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("keys.toml");
    let err = Settings::load(
        &cli(&["--keybinds", missing.to_str().unwrap()]),
        locations(dir.path()),
    )
    .unwrap_err()
    .to_string();
    assert!(
        err.starts_with("cannot read ") && err.contains("keys.toml"),
        "{err}"
    );
}

#[test]
fn a_bad_file_names_itself() {
    let dir = tempfile::tempdir().unwrap();
    let locations = locations(dir.path());
    std::fs::create_dir_all(dir.path().join("config")).unwrap();
    std::fs::write(&locations.config, "colour = 1").unwrap();
    let err = Settings::load(&cli(&[]), locations)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("config.toml: line 1: unknown field `colour`"),
        "{err}"
    );
}

#[test]
fn config_roundtrip_save_load() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let settings = Settings {
        config_path: Some(path.clone()),
        default_difficulty: Difficulty::Hard,
        ..Settings::default()
    };
    settings.save_config().unwrap();
    let loaded = FileConfig::read_required(&path).unwrap();
    assert_eq!(loaded.theme.as_deref(), Some("default"));
    assert_eq!(loaded.rules_profile, Some(RulesProfileId::Standard));
    assert_eq!(loaded.default_difficulty, Some(Difficulty::Hard));
}

#[test]
fn saving_keeps_the_data_directories() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let settings = Settings {
        config_path: Some(path.clone()),
        recordings_dir: Some(dir.path().join("my \"recordings\"")),
        scenarios_dir: Some(dir.path().join("packs")),
        ..Settings::default()
    };
    settings.save_config().unwrap();
    let loaded = FileConfig::read_required(&path).unwrap();
    assert_eq!(loaded.recordings_dir, settings.recordings_dir);
    assert_eq!(loaded.scenarios_dir, settings.scenarios_dir);
    assert_eq!(loaded.theme.as_deref(), Some("default"));
}

#[test]
fn the_log_file_flag_overrides_its_key_and_is_never_saved() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "log_file = \"/from/config.log\"").unwrap();
    let named = ["--config", path.to_str().unwrap()];
    let from_key = Settings::load(&cli(&named), locations(dir.path())).unwrap();
    assert_eq!(
        from_key.log_file.as_deref(),
        Some(Path::new("/from/config.log"))
    );

    let args = [named[0], named[1], "--log-file", "/from/flag.log"];
    let from_flag = Settings::load(&cli(&args), locations(dir.path())).unwrap();
    assert_eq!(
        from_flag.log_file.as_deref(),
        Some(Path::new("/from/flag.log"))
    );
    from_flag.save_config().unwrap();
    let saved = FileConfig::read_required(&path).unwrap();
    assert_eq!(
        saved.log_file.as_deref(),
        Some(Path::new("/from/config.log"))
    );
    assert_eq!(saved.log_level, Some(tracing::Level::INFO));
}

#[test]
fn a_tilde_in_a_configured_path_is_the_home_directory_and_saved_as_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        "recordings_dir = \"~/recs\"\nscenarios_dir = \"~/packs\"\nlog_file = \"~/rrmj.log\"\n",
    )
    .unwrap();
    let home = dir.path().join("home");
    let locations = Locations {
        home: Some(home.clone()),
        ..locations(dir.path())
    };
    let settings = Settings::load(&cli(&["--config", path.to_str().unwrap()]), locations).unwrap();
    assert_eq!(settings.resolved_recordings_dir(), home.join("recs"));
    assert_eq!(settings.resolved_scenarios_dir(), home.join("packs"));
    assert_eq!(settings.log_file, Some(home.join("rrmj.log")));
    settings.save_config().unwrap();
    let saved = FileConfig::read_required(&path).unwrap();
    assert_eq!(saved.recordings_dir.as_deref(), Some(Path::new("~/recs")));
    assert_eq!(saved.log_file.as_deref(), Some(Path::new("~/rrmj.log")));
}

#[test]
fn the_language_is_kept_when_saving() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "language = \"ja\"").unwrap();
    let args = ["--config", path.to_str().unwrap(), "--assets", "mine"];
    let settings = Settings::load(&cli(&args), locations(dir.path())).unwrap();
    assert_eq!(settings.language, "ja");
    assert_eq!(settings.assets.as_deref(), Some(Path::new("mine")));
    settings.save_config().unwrap();
    let saved = FileConfig::read_required(&path).unwrap();
    assert_eq!(saved.language.as_deref(), Some("ja"));
}
