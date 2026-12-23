use rrmj_core::game::Game;
use rrmj_core::rules::RulesConfig;

use super::*;

#[test]
fn each_way_to_win_has_a_numbered_heading() {
    let game = Game::new(RulesConfig::standard(), 7).unwrap();
    let candidates = game.recommendations(0, 8);
    let vm = build(
        &Recommendations::new(candidates.clone(), SeatNames::new(0, 0)),
        &Keybinds::default_map(),
    );
    let headings = vm
        .lines
        .iter()
        .filter(|l| matches!(l, RecLine::Heading(_)))
        .count();
    assert_eq!(headings, candidates.len());
    assert_eq!(
        vm.lines[0],
        RecLine::Title("Win path recommendations".into())
    );
    assert_eq!(vm.hints[2], Hint::new("e/Esc", "close"));
}

#[test]
fn none_says_so() {
    let vm = build(
        &Recommendations::new(Vec::new(), SeatNames::new(0, 0)),
        &Keybinds::default_map(),
    );
    assert_eq!(
        vm.lines[3],
        RecLine::Text("No candidate paths for the current hand.".into())
    );
}
