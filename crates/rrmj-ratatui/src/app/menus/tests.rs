use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::app::tests::{app_in, press};

#[test]
fn a_corrupt_save_does_not_break_the_menus() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    let recordings = dir.path().join("recordings");
    std::fs::create_dir_all(&recordings).unwrap();
    std::fs::write(
        recordings.join("match-1.json"),
        "{\"format_version\": 3, \"ti",
    )
    .unwrap();

    for kind in [RecordingsKind::Saves, RecordingsKind::Replays] {
        app.open_recordings(kind).expect("the list opens");
        let Menu::Recordings(list) = &app.menu else {
            panic!("not a list: {:?}", app.menu);
        };
        assert!(list.entries().is_empty());
    }
}

#[test]
fn a_setting_applies_at_once_and_esc_saves_and_closes() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    let config = dir.path().join("config.toml");
    app.settings.config_path = Some(config.clone());
    app.choose(MainMenuItem::Settings).unwrap();
    let before = app.theme().id;
    press(&mut app, KeyCode::Enter);
    assert_ne!(
        app.theme().id,
        before,
        "the theme changed while the dialog is open"
    );
    press(&mut app, KeyCode::Esc);
    assert!(app.dialog.is_none());
    let saved = std::fs::read_to_string(&config).expect("config written");
    assert!(
        saved.contains(&format!("theme = \"{}\"", app.settings.theme)),
        "{saved}"
    );
}

/// It said "press i" whatever key was bound.
#[test]
fn without_scenarios_the_status_names_the_import_key() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    let text = "[scenarios]\nimport = \"x\"";
    app.settings.keybinds =
        crate::ui::input::Keybinds::parse(text, "keybinds.toml".as_ref()).unwrap();
    app.open_scenarios(Source::Player(dir.path().to_path_buf()))
        .unwrap();
    assert!(
        app.status.ends_with("(press x to import)"),
        "{}",
        app.status
    );
}
