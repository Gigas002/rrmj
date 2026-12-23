use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use rrmj_core::game::Game;
use rrmj_core::rules::RulesConfig;

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

fn list() -> Recommendations {
    let game = Game::new(RulesConfig::standard(), 7).unwrap();
    Recommendations::new(game.recommendations(0, 8), SeatNames::new(0, 0))
}

#[test]
fn scrolling_stops_at_both_ends() {
    let keys = Keybinds::default_map();
    let mut list = list();
    let last = view_model::lines(list.candidates(), list.names()).len() - 1;
    list.key(key(KeyCode::Up), &keys);
    assert_eq!(list.scroll(), 0);
    list.key(key(KeyCode::Down), &keys);
    assert_eq!(list.scroll(), 1.min(last));
    for _ in 0..100 {
        list.key(key(KeyCode::PageDown), &keys);
    }
    assert_eq!(list.scroll(), last);
    list.key(key(KeyCode::PageUp), &keys);
    assert_eq!(list.scroll(), last.saturating_sub(PAGE));
}

#[test]
fn e_and_esc_close_and_q_quits() {
    let keys = Keybinds::default_map();
    let mut list = Recommendations::new(Vec::new(), SeatNames::new(0, 0));
    assert_eq!(list.key(key(KeyCode::Char('e')), &keys), Outcome::Close);
    assert_eq!(list.key(key(KeyCode::Esc), &keys), Outcome::Close);
    assert_eq!(list.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
}
