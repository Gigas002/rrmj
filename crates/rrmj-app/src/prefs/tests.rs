use super::*;

#[test]
fn unknown_values_snap_to_the_default() {
    assert_eq!(normalize_cpu(999), DEFAULT_CPU_MS);
    assert_eq!(normalize_cpu(300), 300);
    assert_eq!(normalize_turn(7), DEFAULT_TURN_MS);
    assert_eq!(normalize_turn(0), 0);
    assert_eq!(normalize_response(2), DEFAULT_RESPONSE_MS);
    assert_eq!(normalize_response(15_000), 15_000);
    assert_eq!(Timers::new(1, 2, 3), Timers::default());
}

#[test]
fn cycling_wraps_through_the_presets() {
    let mut timers = Timers::new(0, 60_000, 15_000);
    timers.cycle_cpu();
    timers.cycle_turn();
    timers.cycle_response();
    assert_eq!(timers, Timers::new(150, 0, 0));
    let mut timers = Timers::new(2000, 0, 0);
    timers.cycle_cpu();
    assert_eq!(timers.cpu_step_delay_ms, 0);
}

#[test]
fn difficulty_cycles() {
    assert_eq!(cycle_difficulty(Difficulty::Easy), Difficulty::Medium);
    assert_eq!(cycle_difficulty(Difficulty::Medium), Difficulty::Hard);
    assert_eq!(cycle_difficulty(Difficulty::Hard), Difficulty::Easy);
}
