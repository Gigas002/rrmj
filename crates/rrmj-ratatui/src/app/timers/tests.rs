use rrmj_core::state::HandPhase;

use super::ActionTimerState;
use rrmj_app::TimerKind;

#[test]
fn a_timer_runs_only_for_the_phases_with_a_limit() {
    let mut timer = ActionTimerState::default();
    timer.sync(0, HandPhase::Draw, 30_000, 5_000);
    assert_eq!(timer.remaining_ms(), None);
    assert!(!timer.is_expired());

    timer.sync(0, HandPhase::Discard, 30_000, 5_000);
    let seat = timer.seat_timer(TimerKind::Turn).expect("turn timer");
    assert_eq!(seat.total_ms, 30_000);
    assert!(seat.remaining_ms <= 30_000);
    assert!(!timer.is_expired());

    timer.sync(1, HandPhase::Reaction, 30_000, 0);
    assert_eq!(timer.remaining_ms(), None, "a zero limit is off");
}

#[test]
fn the_same_seat_and_phase_keep_their_deadline() {
    let mut timer = ActionTimerState::default();
    timer.sync(2, HandPhase::Discard, 30_000, 5_000);
    timer.sync(2, HandPhase::Discard, 5_000, 5_000);
    assert_eq!(timer.seat_timer(TimerKind::Turn).unwrap().total_ms, 30_000);
    timer.reset();
    assert_eq!(timer.remaining_ms(), None);
}
