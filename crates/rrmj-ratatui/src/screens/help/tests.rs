use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

#[test]
fn h_esc_and_q_close_it() {
    let keys = Keybinds::default_map();
    let mut help = Help::new(Context::Menu);
    for code in [KeyCode::Char('h'), KeyCode::Esc, KeyCode::Char('q')] {
        assert_eq!(help.key(key(code), &keys), Outcome::Close, "{code:?}");
    }
    assert_eq!(help.key(key(KeyCode::Enter), &keys), Outcome::Stay);
}

#[test]
fn it_scrolls_to_its_last_line_and_back() {
    let keys = Keybinds::default_map();
    let mut help = Help::new(Context::Table);
    help.key(key(KeyCode::Up), &keys);
    assert_eq!(help.scroll(), 0);
    for _ in 0..20 {
        help.key(key(KeyCode::PageDown), &keys);
    }
    assert_eq!(help.scroll(), view_model::line_count() - 1);
    help.key(key(KeyCode::Up), &keys);
    assert_eq!(help.scroll(), view_model::line_count() - 2);
}
