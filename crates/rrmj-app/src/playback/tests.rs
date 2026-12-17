use std::time::Duration;

use super::*;

const MS: fn(u64) -> Duration = Duration::from_millis;

fn playback(name: &str, delay: u64) -> Playback {
    let path = format!(
        "{}/../../examples/scenarios/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let recording = crate::recordings::read(std::path::Path::new(&path)).unwrap();
    Playback::new(recording, delay).unwrap()
}

#[test]
fn a_step_matches_the_recording_applied_that_far() {
    let mut replay = playback("dealer_tsumo", 0);
    assert_eq!(replay.current_event(), None);
    replay.step_forward().unwrap();
    let expected = replay.player().recording().apply_until(0).unwrap();
    assert_eq!(replay.player().game().snapshot(), expected.snapshot());
    replay.step_back().unwrap();
    assert_eq!(replay.player().event_index(), None);
}

#[test]
fn autoplay_steps_on_the_clock() {
    let mut replay = playback("match_finished", 500);
    replay.toggle(MS(0));
    assert!(replay.is_playing());
    replay.tick(MS(0)).unwrap();
    assert_eq!(replay.player().event_index(), Some(0));
    replay.tick(MS(499)).unwrap();
    assert_eq!(replay.player().event_index(), Some(0));
    replay.tick(MS(500)).unwrap();
    assert_eq!(replay.player().event_index(), Some(1));
    assert!(replay.position_label().ends_with(" · playing"));

    replay.toggle(MS(600));
    assert!(!replay.is_playing());
    replay.tick(MS(5_000)).unwrap();
    assert_eq!(replay.player().event_index(), Some(1));
}

#[test]
fn a_manual_step_stops_autoplay_and_the_end_stops_it_too() {
    let mut replay = playback("match_finished", 0);
    replay.toggle(MS(0));
    replay.step_forward().unwrap();
    assert!(!replay.is_playing());

    replay.seek_end().unwrap();
    let last = replay.player().event_count() - 1;
    assert_eq!(replay.player().event_index(), Some(last));
    replay.toggle(MS(0));
    assert!(!replay.is_playing(), "nothing left to play");
    assert!(
        replay
            .position_label()
            .starts_with(&format!("Event {}/", last + 1))
    );
}

#[test]
fn seeking_by_hand() {
    let mut replay = playback("match_finished", 0);
    let hands = replay.player().hand_boundaries().len();
    replay.seek_next_hand().unwrap();
    if hands > 1 {
        assert_eq!(
            replay.player().event_index(),
            Some(replay.player().hand_boundaries()[1])
        );
    }
    replay.seek_prev_hand().unwrap();
    replay.seek_prev_hand().unwrap();
    assert_eq!(
        replay.player().event_index(),
        None,
        "back past the first hand is the start"
    );
    assert!(replay.position_label().starts_with("Event start / "));
}

#[test]
fn a_discard_points_at_its_river_tile() {
    let mut replay = playback("draw_after_discard", 0);
    for _ in 0..replay.player().event_count() {
        replay.step_forward().unwrap();
        if let Some(Event::Discarded { seat, .. }) = replay.current_event() {
            let seat = *seat;
            let river = replay.player().game().hand().discards(seat).len();
            assert_eq!(replay.recent_discard(), Some((seat, river - 1)));
            return;
        }
        assert_eq!(replay.recent_discard(), None);
    }
    panic!("the fixture has a discard");
}
