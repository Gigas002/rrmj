use rrmj_app::{Playback, RecordingEntry};

use super::ReplayReview;

fn review() -> ReplayReview {
    let text = include_str!("../../../../../examples/scenarios/match_finished.json");
    let recording = rrmj_app::recordings::from_json(text, "<test>").unwrap();
    let entry = RecordingEntry {
        path: "match_finished.json".into(),
        recording_id: "match_finished".into(),
        label: "match finished".into(),
        detail: String::new(),
    };
    ReplayReview::new(entry, Playback::new(recording, 0).unwrap())
}

#[test]
fn the_log_follows_the_cursor() {
    let mut review = review();
    assert_eq!(review.status(), "Match start");
    assert_eq!(
        review.event_lines().len(),
        review.playback.player().event_count() + 1
    );
    for _ in 0..5 {
        review.playback.step_forward().unwrap();
    }
    assert_eq!(review.cursor_line_index(), 5);
    review.sync_event_scroll_to_cursor(3);
    assert_eq!(review.event_scroll, 3);
    review.scroll_events(-10, 3);
    assert_eq!(review.event_scroll, 0);
    assert_ne!(review.status(), "Match start");
}

#[test]
fn the_view_seat_wraps() {
    let mut review = review();
    review.set_view_seat(6);
    assert_eq!(review.view_seat, 2);
    review.cycle_view_seat();
    review.cycle_view_seat();
    assert_eq!(review.view_seat, 0);
}
