use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

#[test]
fn h_esc_and_q_close_it() {
    let keys = Keybinds::default_map();
    let help = Help::new(Context::Menu);
    for code in [KeyCode::Char('h'), KeyCode::Esc, KeyCode::Char('q')] {
        assert_eq!(help.key(key(code), &keys), Outcome::Close, "{code:?}");
    }
    assert_eq!(help.key(key(KeyCode::Enter), &keys), Outcome::Stay);
}
