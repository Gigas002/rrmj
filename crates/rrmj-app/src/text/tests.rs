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

#[test]
fn seats_and_difficulties_have_names() {
    let names: Vec<_> = (0..5).map(seat_name).collect();
    assert_eq!(names, ["East", "South", "West", "North", "Seat"]);
    assert_eq!(difficulty_label(rrmj_core::ai::Difficulty::Hard), "Hard");
}

#[test]
fn timer_labels() {
    assert_eq!(label_cpu(0), "instant");
    assert_eq!(label_cpu(150), "150 ms");
    assert_eq!(label_cpu(2000), "2 s");
    assert_eq!(label_turn(0), "off");
    assert_eq!(label_response(5_000), "5 s");
    let timer = |kind, remaining_ms| SeatTimer {
        kind,
        remaining_ms,
        total_ms: 30_000,
    };
    assert_eq!(
        format_decision_timer(timer(TimerKind::Turn, 27_001)),
        "turn 28s"
    );
    assert_eq!(
        format_decision_timer(timer(TimerKind::Response, 0)),
        "call 0s"
    );
}
