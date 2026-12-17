use super::{LoadGameSetup, LoadSetupField};
use rrmj_app::{RecordingEntry, Timers};

#[test]
fn the_selected_field_cycles_its_value() {
    let text = include_str!("../../../../../examples/scenarios/dealer_tsumo.json");
    let recording = rrmj_app::recordings::from_json(text, "<test>").unwrap();
    let entry = RecordingEntry {
        path: "test.json".into(),
        recording_id: "test".into(),
        label: "test".into(),
        detail: String::new(),
    };
    let mut load = LoadGameSetup::new(entry, recording, 0, Timers::default());
    let seat = load.resume.selected_seat;
    load.cycle_selected();
    assert_eq!(load.resume.selected_seat, (seat + 1) % 4);
    load.select_next();
    assert_eq!(load.selected, LoadSetupField::CpuStepDelay);
    let before = load.resume.timers;
    load.cycle_selected();
    assert_ne!(load.resume.timers, before);
    load.select_prev();
    load.select_prev();
    assert_eq!(load.selected, LoadSetupField::Confirm);
}
