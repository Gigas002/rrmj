use std::io::Write;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tempfile::NamedTempFile;

use crate::ui::input::key::{BindAction, KeyChord, parse_key_spec};
use crate::ui::input::keybinds::{Keybinds, format_chord};

#[test]
fn default_map_is_complete() {
    let binds = Keybinds::default_map();
    assert_eq!(
        binds.chord(BindAction::Help),
        KeyChord::new(KeyCode::Char('h'), KeyModifiers::empty())
    );
    assert!(binds.entries().len() >= 20);
    assert_eq!(
        binds.chord(BindAction::MainMenu),
        KeyChord::new(KeyCode::Char('m'), KeyModifiers::empty())
    );
}

#[test]
fn parse_key_spec_supports_named_keys() {
    let chord = parse_key_spec("enter").unwrap();
    assert_eq!(chord.code, KeyCode::Enter);
    let chord = parse_key_spec("ctrl+q").unwrap();
    assert_eq!(chord.code, KeyCode::Char('q'));
    assert!(chord.modifiers.contains(KeyModifiers::CONTROL));
}

#[test]
fn unknown_action_in_file_errors() {
    let mut file = NamedTempFile::new().unwrap();
    write!(
        file,
        r#"
[global]
unknown_action = "x"
"#
    )
    .unwrap();
    let err = Keybinds::load(file.path(), true).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("unknown action"));
    assert!(
        msg.starts_with(&format!("{}: ", file.path().display())),
        "names the file: {msg}"
    );
}

#[test]
fn enter_binds_multiple_activate_actions() {
    let binds = Keybinds::default_map();
    let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::empty());
    assert!(binds.action_for(&enter).is_some());
    let enter = KeyChord::new(enter.code, enter.modifiers);
    assert!(binds.pressed(enter, BindAction::MenuSelect));
    assert!(binds.pressed(enter, BindAction::Confirm));
    assert!(binds.pressed(enter, BindAction::Continue));
}

#[test]
fn file_overrides_defaults() {
    let mut file = NamedTempFile::new().unwrap();
    write!(
        file,
        r#"
[global]
help = "?"
"#
    )
    .unwrap();
    let binds = Keybinds::load(file.path(), true).unwrap();
    assert_eq!(
        binds.chord(BindAction::Help),
        KeyChord::new(KeyCode::Char('?'), KeyModifiers::empty())
    );
    assert_eq!(
        binds.chord(BindAction::Quit),
        KeyChord::new(KeyCode::Char('q'), KeyModifiers::empty())
    );
}

#[test]
fn pressed_answers_for_every_action_sharing_a_key() {
    let binds = Keybinds::default_map();
    let enter = KeyChord::new(KeyCode::Enter, KeyModifiers::NONE);
    assert!(binds.pressed(enter, BindAction::MenuSelect));
    assert!(binds.pressed(enter, BindAction::Confirm));
    assert!(binds.activates(enter));
    assert!(!binds.activates(KeyChord::new(KeyCode::Esc, KeyModifiers::NONE)));
}

#[test]
fn the_space_key_is_named() {
    let binds = Keybinds::default_map();
    assert_eq!(format_chord(binds.chord(BindAction::MenuToggle)), "Space");
    assert_eq!(
        format_chord(KeyChord::new(KeyCode::Char(' '), KeyModifiers::CONTROL)),
        "Ctrl+Space"
    );
}
