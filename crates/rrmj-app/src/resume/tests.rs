use rrmj_core::agent::PlayerSlot;

use super::*;

fn setup(fallback_seat: usize) -> ResumeSetup {
    let text = include_str!("../../../../examples/scenarios/dealer_tsumo.json");
    let mut recording = crate::recordings::from_json(text, "<test>").unwrap();
    recording.human_seat = None;
    recording.cpu_step_delay_ms = Some(999);
    recording.turn_timer_ms = None;
    let entry = RecordingEntry {
        path: "test.json".into(),
        recording_id: "test".into(),
        label: "test".into(),
        detail: String::new(),
    };
    ResumeSetup::new(
        entry,
        recording,
        fallback_seat,
        Timers::new(150, 10_000, 1_000),
    )
}

#[test]
fn missing_values_come_from_the_fallback_and_odd_ones_snap() {
    let load = setup(2);
    assert_eq!(load.saved_human_seat, 2);
    assert!(load.using_saved_seat());
    assert_eq!(load.timers.cpu_step_delay_ms, crate::prefs::DEFAULT_CPU_MS);
    assert_eq!(load.timers.turn_timer_ms, 10_000);
}

#[test]
fn a_study_seat_remaps_the_agents() {
    let mut load = setup(0);
    load.cycle_seat();
    assert!(!load.using_saved_seat());
    let game = load.game_setup();
    assert_eq!(game.slots[1], PlayerSlot::Human);
    assert_eq!(game.slots[0], PlayerSlot::Cpu);
}

#[test]
fn a_scenario_entry_stands_for_a_recording_entry() {
    let load = setup(0);
    let scenario = ScenarioEntry {
        path: "s.json".into(),
        id: "s".into(),
        title: "Title".into(),
        description: "About".into(),
        tags: Vec::new(),
    };
    let from = ResumeSetup::from_scenario(scenario, load.recording, 0, Timers::default());
    assert_eq!(from.entry.label, "Title");
    assert_eq!(from.entry.detail, "About");
    assert_eq!(from.entry.recording_id, "s");
}
