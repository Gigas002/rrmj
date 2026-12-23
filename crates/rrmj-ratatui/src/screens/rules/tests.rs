use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;
use crate::screens::rules::content::tests::repo_lines;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

#[test]
fn scrolling_stops_at_both_ends() {
    let keys = Keybinds::default_map();
    let mut rules = Rules::new(repo_lines());
    rules.key(key(KeyCode::Up), &keys);
    assert_eq!(rules.scroll(), 0);
    rules.key(key(KeyCode::PageDown), &keys);
    assert_eq!(rules.scroll(), PAGE);
    for _ in 0..100 {
        rules.key(key(KeyCode::PageDown), &keys);
    }
    assert_eq!(rules.scroll(), repo_lines().len() - 1);
}

#[test]
fn its_key_y_esc_and_q_close_it() {
    let keys = Keybinds::default_map();
    let mut rules = Rules::new(repo_lines());
    for code in [
        KeyCode::Char('?'),
        KeyCode::Char('y'),
        KeyCode::Esc,
        KeyCode::Char('q'),
    ] {
        assert_eq!(rules.key(key(code), &keys), Outcome::Close, "{code:?}");
    }
}
