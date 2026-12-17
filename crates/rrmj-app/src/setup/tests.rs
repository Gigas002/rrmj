use super::*;

fn humans(setup: &MatchSetup) -> Vec<usize> {
    (0..4)
        .filter(|&s| setup.slots[s] == PlayerSlot::Human)
        .collect()
}

#[test]
fn a_new_setup_has_one_human() {
    let setup = MatchSetup::new(Difficulty::Hard, 2, Timers::default());
    assert_eq!(humans(&setup), [2]);
    assert_eq!(setup.difficulties, [Difficulty::Hard; 4]);
    assert_eq!(
        MatchSetup::new(Difficulty::Easy, 6, Timers::default()).human_seat,
        2
    );
}

#[test]
fn toggling_keeps_exactly_one_human() {
    // Today the toggle changes nothing (docs/AUDIT.md, finding on the seat toggle).
    let mut setup = MatchSetup::new(Difficulty::Easy, 0, Timers::default());
    setup.toggle_slot(3);
    assert_eq!(humans(&setup), [0]);
}

#[test]
fn the_only_human_stays_human() {
    let mut setup = MatchSetup::new(Difficulty::Easy, 1, Timers::default());
    setup.toggle_slot(1);
    assert_eq!(humans(&setup), [1]);
}

#[test]
fn the_human_seat_cycles_and_difficulty_changes_only_for_cpus() {
    let mut setup = MatchSetup::new(Difficulty::Easy, 3, Timers::default());
    setup.next_human_seat();
    assert_eq!(humans(&setup), [0]);
    setup.cycle_difficulty(0);
    assert_eq!(setup.difficulties[0], Difficulty::Easy);
    setup.cycle_difficulty(1);
    assert_eq!(setup.difficulties[1], Difficulty::Medium);
}

#[test]
fn the_game_setup_seeds_each_cpu_by_seat() {
    let setup = MatchSetup::new(Difficulty::Medium, 0, Timers::default());
    let game = setup.to_game_setup(10);
    assert_eq!(game.seat_ai[0], None);
    assert_eq!(game.seat_ai[1], Some(AiConfig::medium(11)));
    assert_eq!(game.seat_ai[3], Some(AiConfig::medium(13)));
    assert_eq!(game.default_ai, AiConfig::medium(10));
}
