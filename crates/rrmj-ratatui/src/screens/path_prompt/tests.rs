use std::path::PathBuf;

use super::*;

fn key(code: KeyCode, modifiers: KeyModifiers) -> Key {
    Key::new(code, modifiers)
}

#[test]
fn typing_edits_the_suggested_path_and_enter_takes_it_trimmed() {
    let keys = Keybinds::default_map();
    let mut prompt = PathPrompt::new(Purpose::Save, &PathBuf::from("/s/a.json"));
    prompt.key(key(KeyCode::Char('x'), KeyModifiers::NONE), &keys);
    prompt.key(key(KeyCode::Char('Q'), KeyModifiers::SHIFT), &keys);
    prompt.key(key(KeyCode::Char(' '), KeyModifiers::NONE), &keys);
    assert_eq!(prompt.path(), "/s/a.jsonxQ ");
    assert_eq!(
        prompt.key(key(KeyCode::Enter, KeyModifiers::NONE), &keys),
        Outcome::Confirm("/s/a.jsonxQ".into())
    );
}

#[test]
fn letters_bound_elsewhere_are_typed_and_control_keys_are_not() {
    let keys = Keybinds::default_map();
    let mut prompt = PathPrompt::new(Purpose::Import, &PathBuf::from(""));
    for c in ['q', 'h', 'm'] {
        assert_eq!(
            prompt.key(key(KeyCode::Char(c), KeyModifiers::NONE), &keys),
            Outcome::Stay
        );
    }
    prompt.key(key(KeyCode::Char('w'), KeyModifiers::CONTROL), &keys);
    assert_eq!(prompt.path(), "qhm");
}

#[test]
fn backspace_erases_and_esc_cancels() {
    let keys = Keybinds::default_map();
    let mut prompt = PathPrompt::new(Purpose::Import, &PathBuf::from("ab"));
    prompt.key(key(KeyCode::Backspace, KeyModifiers::NONE), &keys);
    assert_eq!(prompt.path(), "a");
    assert_eq!(
        prompt.key(key(KeyCode::Esc, KeyModifiers::NONE), &keys),
        Outcome::Cancel
    );
}
