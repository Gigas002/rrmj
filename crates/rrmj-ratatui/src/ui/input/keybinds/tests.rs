use std::io::Write;

use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use tempfile::NamedTempFile;

use crate::ui::input::key::{BindAction, KeyChord, parse_key_spec};
use crate::ui::input::keybinds::{BINDINGS, Keybinds, format_chord};

#[test]
fn default_map_is_complete() {
    let binds = Keybinds::default_map();
    assert_eq!(
        binds.chord(BindAction::Help),
        KeyChord::new(KeyCode::Char('h'), KeyModifiers::empty())
    );
    for binding in BINDINGS {
        binds.chord(binding.action); // panics without one
    }
    assert_eq!(
        binds.chord(BindAction::MainMenu),
        KeyChord::new(KeyCode::Char('m'), KeyModifiers::empty())
    );
}

/// The shipped example lists every action, bound to its built-in key.
#[test]
fn the_example_file_is_the_built_in_map() {
    let text = include_str!("../../../../../../examples/keybinds.toml");
    let table: toml::Table = toml::from_str(text).unwrap();
    for binding in BINDINGS {
        let key = table.get(binding.section).and_then(|s| s.get(binding.name));
        assert!(key.is_some(), "{}.{}", binding.section, binding.name);
    }
    let example = Keybinds::parse(text, "keybinds.toml".as_ref()).unwrap();
    assert_eq!(example, Keybinds::default_map());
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
    let enter = KeyChord::new(KeyCode::Enter, KeyModifiers::NONE);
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

/// A capital, a sign typed with Shift (as Windows reports it) and Shift+Tab could be bound
/// but never pressed: the terminal spells them otherwise than the file.
#[test]
fn a_key_matches_however_the_terminal_spells_it() {
    let bound = |spec: &str, code, modifiers| {
        let text = format!("[global]\nhelp = \"{spec}\"");
        let keys = Keybinds::parse(&text, "keybinds.toml".as_ref()).unwrap();
        keys.pressed(KeyChord::new(code, modifiers), BindAction::Help)
    };
    let (none, shift) = (KeyModifiers::NONE, KeyModifiers::SHIFT);
    assert!(bound("shift+h", KeyCode::Char('H'), shift));
    assert!(bound("shift+h", KeyCode::Char('H'), none));
    assert!(!bound("h", KeyCode::Char('H'), shift));
    assert!(bound("?", KeyCode::Char('?'), shift));
    assert!(bound("shift+tab", KeyCode::BackTab, shift));
    assert!(!bound("tab", KeyCode::BackTab, shift));
    assert!(bound("ж", KeyCode::Char('ж'), none));
}
