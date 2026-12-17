use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use rrmj_core::agent::PlayerSlot;

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

fn form() -> NewGame {
    NewGame::new(Difficulty::Medium, 0, Timers::new(300, 30_000, 5_000))
}

#[test]
fn the_cursor_wraps_both_ways() {
    let keys = Keybinds::default_map();
    let mut form = form();
    form.key(key(KeyCode::Up), &keys);
    assert_eq!(form.selected(), Field::Confirm);
    form.key(key(KeyCode::Down), &keys);
    assert_eq!(form.selected(), Field::SeatType(0));
}

#[test]
fn space_tab_and_enter_change_the_field_under_the_cursor() {
    let keys = Keybinds::default_map();
    let mut form = form();
    for _ in 0..5 {
        form.key(key(KeyCode::Down), &keys);
    }
    assert_eq!(form.selected(), Field::SeatDifficulty(1));
    assert_eq!(form.setup().slots[1], PlayerSlot::Cpu);
    form.key(key(KeyCode::Char(' ')), &keys);
    assert_eq!(form.setup().difficulties[1], Difficulty::Hard);
    form.key(key(KeyCode::Tab), &keys);
    assert_eq!(form.setup().difficulties[1], Difficulty::Easy);
    form.key(key(KeyCode::Enter), &keys);
    assert_eq!(form.setup().difficulties[1], Difficulty::Medium);
}

#[test]
fn enter_on_start_starts_with_the_setup_shown() {
    let keys = Keybinds::default_map();
    let mut form = form();
    form.key(key(KeyCode::Up), &keys);
    form.key(key(KeyCode::Up), &keys);
    form.key(key(KeyCode::Char(' ')), &keys);
    let shown = form.setup().clone();
    form.key(key(KeyCode::Down), &keys);
    assert_eq!(form.key(key(KeyCode::Enter), &keys), Outcome::Start);
    assert_eq!(form.into_setup(), shown);
}

#[test]
fn esc_goes_back_and_q_quits() {
    let keys = Keybinds::default_map();
    let mut form = form();
    assert_eq!(form.key(key(KeyCode::Esc), &keys), Outcome::Back);
    assert_eq!(form.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
}
