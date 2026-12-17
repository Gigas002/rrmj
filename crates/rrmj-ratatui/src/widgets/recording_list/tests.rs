use std::path::PathBuf;

use super::*;

#[test]
fn one_line_per_recording_with_the_cursor_on_one() {
    let entry = |id: &str, label: &str, detail: &str| RecordingEntry {
        path: PathBuf::from(id),
        recording_id: id.into(),
        label: label.into(),
        detail: detail.into(),
    };
    let entries = [entry("a", "East 1", "saved"), entry("b", "South 2", "old")];
    let lines = props(&entries, 1, "none");
    assert_eq!(
        lines[1],
        MenuLine::Item {
            label: "South 2".into(),
            detail: Some("old".into()),
            selected: true
        }
    );
    assert!(matches!(
        lines[0],
        MenuLine::Item {
            selected: false,
            ..
        }
    ));
}

#[test]
fn no_recordings_say_so() {
    assert_eq!(
        props(&[], 0, "No saves.")[0],
        MenuLine::Text("No saves.".into())
    );
}
