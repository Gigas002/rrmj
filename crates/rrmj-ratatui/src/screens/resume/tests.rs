use std::path::PathBuf;

use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use rrmj_app::{RecordingEntry, Timers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

/// A resume setup for a save made in seat 2.
pub(super) fn setup() -> ResumeSetup {
    let text = include_str!("../../../../../examples/scenarios/dealer_tsumo.json");
    let mut recording = rrmj_app::recordings::from_json(text, "<test>").unwrap();
    recording.human_seat = Some(2);
    let entry = RecordingEntry {
        path: PathBuf::from("save.rrmj.json"),
        recording_id: "save".into(),
        label: "East 2".into(),
        detail: "about".into(),
    };
    ResumeSetup::new(entry, recording, 0, Timers::new(300, 30_000, 5_000))
}

#[test]
fn the_seat_cycles_and_enter_on_the_last_entry_starts() {
    let keys = Keybinds::default_map();
    let mut picker = Resume::new(Kind::Save, setup());
    assert_eq!(picker.setup().selected_seat, 2);
    picker.key(key(KeyCode::Char(' ')), &keys);
    assert_eq!(picker.setup().selected_seat, 3);
    picker.key(key(KeyCode::Enter), &keys);
    assert_eq!(picker.setup().selected_seat, 0, "enter changes a field too");
    picker.key(key(KeyCode::Up), &keys);
    assert_eq!(picker.selected(), Field::Confirm);
    assert_eq!(picker.key(key(KeyCode::Enter), &keys), Outcome::Start);
    assert_eq!(picker.into_setup().selected_seat, 0);
}

#[test]
fn the_timers_change_on_their_fields() {
    let keys = Keybinds::default_map();
    let mut picker = Resume::new(Kind::Scenario, setup());
    picker.key(key(KeyCode::Down), &keys);
    picker.key(key(KeyCode::Down), &keys);
    let before = picker.setup().timers.turn_timer_ms;
    picker.key(key(KeyCode::Tab), &keys);
    assert_ne!(picker.setup().timers.turn_timer_ms, before);
    assert_eq!(picker.key(key(KeyCode::Esc), &keys), Outcome::Back);
    assert_eq!(picker.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
}

#[cfg(feature = "debug-menu")]
#[test]
fn a_debug_scenario_asks_only_the_seat() {
    let keys = Keybinds::default_map();
    let mut picker = Resume::new(Kind::Debug, setup());
    picker.key(key(KeyCode::Down), &keys);
    assert_eq!(picker.selected(), Field::Confirm);
    picker.key(key(KeyCode::Down), &keys);
    assert_eq!(picker.selected(), Field::HumanSeat);
}
