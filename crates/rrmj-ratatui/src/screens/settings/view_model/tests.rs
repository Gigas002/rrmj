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
            label: format!("Theme: {}", Theme::named("default").label),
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
