use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

#[test]
fn s_and_esc_close_and_q_quits() {
    let keys = Keybinds::default_map();
    assert_eq!(Scores.key(key(KeyCode::Char('s')), &keys), Outcome::Close);
    assert_eq!(Scores.key(key(KeyCode::Esc), &keys), Outcome::Close);
    assert_eq!(Scores.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
    assert_eq!(Scores.key(key(KeyCode::Enter), &keys), Outcome::Stay);
}
