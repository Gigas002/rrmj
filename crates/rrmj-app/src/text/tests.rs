use rrmj_core::replay::GameStatus;

use super::*;

fn recording() -> GameRecording {
    crate::recordings::from_json(
        include_str!("../../../../examples/scenarios/dealer_tsumo.json"),
        "<test>",
    )
    .unwrap()
}

#[test]
fn a_label_is_the_title_or_the_round_and_hand() {
    let mut recording = recording();
    recording.meta.title = Some("My save".into());
    assert_eq!(recording_label(&recording), "My save");
    recording.meta.title = None;
    assert_eq!(
        recording_label(&recording),
        format!(
            "Round {} · kyoku {}",
            recording.round_wind.as_str(),
            recording.kyoku
        )
    );
}

#[test]
fn a_detail_depends_on_the_status() {
    let mut recording = recording();
    recording.game_status = GameStatus::InProgress;
    assert!(recording_detail(&recording).starts_with("East seat "));
    recording.game_status = GameStatus::Finished;
    assert!(recording_detail(&recording).contains(" hands · final "));
}
