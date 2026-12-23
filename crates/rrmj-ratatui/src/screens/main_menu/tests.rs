use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

#[test]
fn the_cursor_moves_within_the_menu() {
    let keys = Keybinds::default_map();
    let mut menu = MainMenu::default();
    assert_eq!(menu.key(key(KeyCode::Up), &keys), Outcome::Stay);
    assert_eq!(menu.selected(), Item::NewGame, "stops at the top");
    for _ in 0..20 {
        menu.key(key(KeyCode::Down), &keys);
    }
    assert_eq!(menu.selected(), Item::Exit, "stops at the bottom");
}

#[test]
fn enter_chooses_and_q_quits() {
    let keys = Keybinds::default_map();
    let mut menu = MainMenu::at(Item::Replays);
    assert_eq!(
        menu.key(key(KeyCode::Enter), &keys),
        Outcome::Chosen(Item::Replays)
    );
    assert_eq!(menu.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
}
