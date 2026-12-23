use super::*;

#[test]
fn example_config_matches_defaults() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/config.toml");
    let file = FileConfig::read_required(&example).unwrap();
    let resolved = Settings::resolve(
        &Cli::default(),
        &file,
        &GuiConfig::default(),
        None,
        None,
        Locations::default(),
    )
    .unwrap();
    assert_eq!(resolved, Settings::default());
}

#[test]
fn cli_pack_overrides_gui_config_and_save_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let locs = Locations::in_dirs(dir.path(), dir.path());
    let mut settings = Settings::resolve(
        &Cli {
            pack: Some("sakura".into()),
            ..Cli::default()
        },
        &FileConfig::default(),
        &GuiConfig {
            pack: Some("other".into()),
            reduced_motion: true,
        },
        Some(locs.config.clone()),
        Some(locs.gui_config.clone()),
        locs.clone(),
    )
    .unwrap();
    assert_eq!(settings.pack.as_deref(), Some("sakura"));
    assert!(settings.reduced_motion);

    settings.human_seat = 2;
    settings.save_all().unwrap();

    let reloaded = Settings::load(&Cli::default(), locs).unwrap();
    assert_eq!(reloaded.human_seat, 2);
    assert_eq!(reloaded.pack.as_deref(), Some("sakura"));
    assert!(reloaded.reduced_motion);
}
