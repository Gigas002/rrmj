use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

#[test]
fn each_entry_says_what_to_do() {
    let keys = Keybinds::default_map();
    let mut pause = Pause::default();
    assert_eq!(pause.key(key(KeyCode::Enter), &keys), Outcome::Resume);
    pause.key(key(KeyCode::Down), &keys);
    assert_eq!(pause.key(key(KeyCode::Enter), &keys), Outcome::Save);
    pause.key(key(KeyCode::Down), &keys);
    assert_eq!(pause.key(key(KeyCode::Enter), &keys), Outcome::MainMenu);
    pause.key(key(KeyCode::Down), &keys);
    assert_eq!(pause.key(key(KeyCode::Enter), &keys), Outcome::Quit);
    pause.key(key(KeyCode::Down), &keys);
    assert_eq!(pause.selected(), Item::Resume, "the cursor wraps");
}

#[test]
fn esc_resumes_and_the_leave_keys_work_here() {
    let keys = Keybinds::default_map();
    let mut pause = Pause::at(Item::Save);
    assert_eq!(pause.key(key(KeyCode::Esc), &keys), Outcome::Resume);
    assert_eq!(pause.key(key(KeyCode::Char('m')), &keys), Outcome::MainMenu);
    assert_eq!(pause.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
}
