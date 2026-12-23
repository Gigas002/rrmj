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
    recording.round_wind = RoundWind::South;
    recording.kyoku = 2;
    assert_eq!(recording_label(&recording), "South 2");
}

#[test]
fn a_detail_depends_on_the_status() {
    let mut recording = recording();
    recording.scores = [24_000, 26_000, 25_000, 25_000];
    recording.dealer = 1;
    recording.human_seat = Some(1);
    recording.honba = 2;
    recording.hand_index = 9;
    let scores = "East (You) 26000, South (Right) 25000, West (Across) 25000, North (Left) 24000";
    recording.game_status = GameStatus::InProgress;
    assert_eq!(recording_detail(&recording), format!("honba 2 · {scores}"));
    recording.game_status = GameStatus::Finished;
    assert_eq!(recording_detail(&recording), format!("9 hands · {scores}"));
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

#[test]
fn melds_have_names() {
    assert_eq!(meld_label(MeldKind::Kan(KanForm::Open)), "minkan");
    assert_eq!(meld_label(MeldKind::Kan(KanForm::Closed)), "ankan");
    assert_eq!(meld_label(MeldKind::Chi), "chi");
}
