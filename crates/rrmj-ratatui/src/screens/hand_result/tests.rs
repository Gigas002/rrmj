use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

#[test]
fn enter_continues_and_the_leave_keys_leave() {
    let keys = Keybinds::default_map();
    let result = HandResult::new(HandResultSummary {
        title: "Ron".into(),
        lines: Vec::new(),
    });
    assert_eq!(result.key(key(KeyCode::Enter), &keys), Outcome::Continue);
    assert_eq!(
        result.key(key(KeyCode::Char('m')), &keys),
        Outcome::MainMenu
    );
    assert_eq!(result.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
    assert_eq!(result.key(key(KeyCode::Esc), &keys), Outcome::Stay);
}
