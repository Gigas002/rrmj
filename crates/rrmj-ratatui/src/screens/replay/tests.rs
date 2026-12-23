use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use rrmj_app::{Playback, RecordingEntry};

use super::*;

pub(super) fn replay() -> Replay {
    let text = include_str!("../../../../../examples/scenarios/match_finished.json");
    let recording = rrmj_app::recordings::from_json(text, "<test>").unwrap();
    let entry = RecordingEntry {
        path: "match_finished.json".into(),
        recording_id: "match_finished".into(),
        label: "match finished".into(),
        detail: String::new(),
    };
    Replay::new(entry, Playback::new(recording, 0).unwrap())
}

fn press(replay: &mut Replay, code: KeyCode) -> Outcome {
    replay
        .key(
            Key::new(code, KeyModifiers::NONE),
            &Keybinds::default_map(),
            Duration::ZERO,
        )
        .unwrap()
}

#[test]
fn stepping_moves_the_cursor() {
    let mut replay = replay();
    assert_eq!(replay.status(), "Match start");
    assert_eq!(
        replay.event_lines().len(),
        replay.playback().player().event_count() + 1
    );
    for _ in 0..15 {
        press(&mut replay, KeyCode::Right);
    }
    assert_eq!(replay.cursor_line(), 15);
    press(&mut replay, KeyCode::Home);
    assert_eq!(replay.cursor_line(), 0);
    press(&mut replay, KeyCode::Right);
    press(&mut replay, KeyCode::Left);
    assert_eq!(replay.cursor_line(), 0);
    assert_eq!(replay.status(), "Match start");
}

#[test]
fn the_seat_changes_by_number_and_wraps_on_tab() {
    let mut replay = replay();
    press(&mut replay, KeyCode::Char('4'));
    assert_eq!(replay.view_seat(), 3);
    press(&mut replay, KeyCode::Tab);
    assert_eq!(replay.view_seat(), 0);
}

#[test]
fn esc_goes_back_and_q_quits() {
    let mut replay = replay();
    assert_eq!(press(&mut replay, KeyCode::Esc), Outcome::Back);
    assert_eq!(press(&mut replay, KeyCode::Char('q')), Outcome::Quit);
}

#[test]
fn space_plays_and_the_clock_moves_it_on() {
    let mut replay = replay();
    press(&mut replay, KeyCode::Char(' '));
    assert!(replay.playback().is_playing());
    replay.update(Duration::from_secs(1)).unwrap();
    assert!(replay.cursor_line() > 0, "a step was played");
}

#[test]
fn the_replay_keys_are_the_bound_ones() {
    let text = "[replay]\nend = \"x\"\nview_seat_3 = \"z\"";
    let keys = Keybinds::parse(text, "keybinds.toml".as_ref()).unwrap();
    let mut replay = replay();
    let mut press = |code| {
        let key = Key::new(code, KeyModifiers::NONE);
        replay.key(key, &keys, Duration::ZERO).unwrap();
        (replay.cursor_line(), replay.view_seat())
    };
    let seat = press(KeyCode::End).1;
    assert_eq!(press(KeyCode::Char('3')), (0, seat), "no longer bound");
    let (cursor, _) = press(KeyCode::Char('x'));
    assert!(cursor > 0);
    assert_eq!(press(KeyCode::Char('z')), (cursor, 2));
}

/// The log went back to the cursor on every frame, so it could not be scrolled away.
#[test]
fn a_scrolled_log_stays_until_the_next_step() {
    let mut replay = replay();
    assert_eq!(replay.scroll(), None, "it follows the cursor");
    press(&mut replay, KeyCode::PageDown);
    press(&mut replay, KeyCode::Down);
    replay.update(Duration::from_secs(1)).unwrap();
    assert_eq!(replay.scroll(), Some(PAGE + 1));
    press(&mut replay, KeyCode::Tab);
    assert_eq!(replay.scroll(), Some(PAGE + 1), "another seat, same place");
    press(&mut replay, KeyCode::Right);
    assert_eq!(replay.scroll(), None);
}
