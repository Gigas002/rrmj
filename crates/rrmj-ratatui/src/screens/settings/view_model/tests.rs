use std::path::PathBuf;

use super::*;
use crate::screens::settings::tests::prefs;

fn files(config: Option<&Path>) -> Files<'_> {
    Files {
        config,
        keybinds: Path::new("/k/keybinds.toml"),
    }
}

#[test]
fn every_preference_with_the_cursor_on_one() {
    let screen = SettingsScreen::new(prefs());
    let config = PathBuf::from("/c/config.toml");
    let vm = build(&screen, files(Some(&config)), &Keybinds::default_map());
    assert_eq!(
        vm.dialog.lines[2],
        FormLine::Item {
            label: "Theme: Default (dark)".into(),
            selected: true
        }
    );
    assert_eq!(
        vm.dialog.lines[5],
        FormLine::Item {
            label: "Preferred human seat: North".into(),
            selected: false
        }
    );
    assert!(
        vm.dialog
            .lines
            .contains(&FormLine::Text("Config file: /c/config.toml".into()))
    );
    assert!(
        vm.dialog
            .lines
            .contains(&FormLine::Text("Keybinds: /k/keybinds.toml".into()))
    );
}

#[test]
fn without_a_config_file_changes_are_said_to_last_until_quit() {
    let vm = build(
        &SettingsScreen::new(prefs()),
        files(None),
        &Keybinds::default_map(),
    );
    assert!(vm.dialog.lines.contains(&FormLine::Text(
        "Config file: none (--no-config): changes last until you quit".into()
    )));
}

#[test]
fn every_palette_has_a_name() {
    for id in Theme::IDS {
        assert_ne!(theme_label(id), id);
    }
}

#[test]
fn it_names_the_key_that_saves() {
    let keys = Keybinds::parse("[global]\nback = \"backspace\"", "k".as_ref()).unwrap();
    let vm = build(&SettingsScreen::new(prefs()), files(None), &keys);
    let about = "Settings — changes saved when you press Backspace";
    assert_eq!(vm.dialog.lines[0], FormLine::Text(about.into()));
}
