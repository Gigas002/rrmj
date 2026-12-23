use std::path::PathBuf;

use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

fn entry(id: &str) -> RecordingEntry {
    RecordingEntry {
        path: PathBuf::from(format!("{id}.rrmj.json")),
        recording_id: id.into(),
        label: id.into(),
        detail: String::new(),
    }
}

#[test]
fn enter_opens_the_recording_under_the_cursor() {
    let keys = Keybinds::default_map();
    let mut list = Recordings::new(Kind::Saves, vec![entry("a"), entry("b")]);
    list.key(key(KeyCode::Down), &keys);
    list.key(key(KeyCode::Down), &keys);
    assert_eq!(list.selected(), 1, "stops at the last");
    assert_eq!(
        list.key(key(KeyCode::Enter), &keys),
        Outcome::Open(entry("b"))
    );
}

#[test]
fn esc_goes_back_and_so_does_enter_on_an_empty_list() {
    let keys = Keybinds::default_map();
    let mut list = Recordings::new(Kind::Replays, vec![entry("a")]);
    assert_eq!(list.key(key(KeyCode::Esc), &keys), Outcome::Back);
    let mut empty = Recordings::new(Kind::Replays, Vec::new());
    assert_eq!(empty.key(key(KeyCode::Down), &keys), Outcome::Stay);
    assert_eq!(empty.key(key(KeyCode::Enter), &keys), Outcome::Back);
    assert_eq!(empty.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
}

#[test]
fn each_kind_lists_its_status_and_returns_to_its_entry() {
    assert_eq!(Kind::Saves.status(), GameStatus::InProgress);
    assert_eq!(Kind::Replays.status(), GameStatus::Finished);
    assert_eq!(Kind::Replays.item(), Item::Replays);
}
