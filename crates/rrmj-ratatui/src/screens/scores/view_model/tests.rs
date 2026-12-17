use rrmj_core::game::Game;
use rrmj_core::rules::RulesConfig;

use super::*;

#[test]
fn seats_rank_by_score_then_seat() {
    let game = Game::new(RulesConfig::standard(), 7).unwrap();
    let mut view = PlayerView::from_game(&game, 1);
    view.scores = [20_000, 30_000, 30_000, 20_000];
    let vm = build(&view, &Keybinds::default_map());
    let order: Vec<(usize, &str, bool)> = vm
        .standings
        .iter()
        .map(|s| (s.place, s.name.as_str(), s.you))
        .collect();
    assert_eq!(
        order,
        [
            (1, "South (You)  (you)", true),
            (2, "West (Right)", false),
            (3, "East (Left)  (dealer)", false),
            (4, "North (Across)", false),
        ]
    );
    assert!(
        vm.header.starts_with("EAST round 1-1  honba 0"),
        "{}",
        vm.header
    );
    assert_eq!(vm.footer, "s or Esc to close");
}
