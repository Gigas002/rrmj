use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

#[test]
fn enter_and_esc_close() {
    let keys = Keybinds::default_map();
    let over = MatchOver::new([25_000; 4], SeatNames::new(0, 0));
    assert_eq!(over.key(key(KeyCode::Enter), &keys), Outcome::Close);
    assert_eq!(over.key(key(KeyCode::Esc), &keys), Outcome::Close);
    assert_eq!(over.key(key(KeyCode::Char('m')), &keys), Outcome::MainMenu);
    assert_eq!(over.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
    assert_eq!(over.key(key(KeyCode::Char('x')), &keys), Outcome::Stay);
}
