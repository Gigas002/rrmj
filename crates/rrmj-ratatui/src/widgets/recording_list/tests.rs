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
    let lines = props(&entries, 1, "none", &Keybinds::default_map());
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
    let keys = Keybinds::parse("[global]\nback = \"backspace\"", "k".as_ref()).unwrap();
    let expected = [
        MenuLine::Text("No saves.".into()),
        MenuLine::Blank,
        MenuLine::Hint("Press Enter or Backspace to return".into()),
    ];
    assert_eq!(props(&[], 0, "No saves.", &keys), expected);
}
