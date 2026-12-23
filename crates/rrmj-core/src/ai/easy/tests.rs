use crate::action::Action;
use crate::agent::{Agent, PendingCall, PlayerView, TurnContext};
use crate::ai::EasyAgent;
use crate::game::Game;
use crate::rules::RulesConfig;
use crate::state::HandPhase;
use crate::tile::Tile;

/// What seat 0 sees with `hand`, `riichi` telling whether the others declared it.
fn view(hand: &str, riichi: bool) -> PlayerView {
    let game = Game::new(RulesConfig::standard(), 1).unwrap();
    let mut view = PlayerView::from_game(&game, 0);
    view.own_concealed = hand.split(' ').map(|t| t.parse().unwrap()).collect();
    for seat in &mut view.seats[1..] {
        seat.riichi = riichi;
    }
    view
}

/// How many of 1000 agents choose `action`.
fn choosing(view: &PlayerView, legal: &[Action], action: Action) -> usize {
    let choices = (0..1000).map(|seed| EasyAgent::new(seed).decide(view, legal));
    choices.filter(|choice| *choice == action).count()
}

/// 123m 456p 789s 11z and 3s 4s, with a lone 9m.
const TENPAI_BY_9M: &str = "1m 2m 3m 4p 5p 6p 6s 7s 8s E E 3s 4s 9m";

#[test]
fn always_takes_a_win() {
    let view = view(TENPAI_BY_9M, false);
    for win in [Action::Tsumo, Action::Ron] {
        let legal = [Action::Discard(Tile::man(9)), Action::Pass, win];
        assert_eq!(choosing(&view, &legal, win), 1000);
    }
}

/// It played at random, and won one hand in a thousand.
#[test]
fn it_builds_its_hand_with_many_mistakes_and_never_folds() {
    for riichi in [false, true] {
        let view = view(TENPAI_BY_9M, riichi);
        let discards = view.own_concealed.iter().copied().map(Action::Discard);
        let legal: Vec<Action> = discards.collect();
        let right = choosing(&view, &legal, Action::Discard(Tile::man(9)));
        assert!((500..800).contains(&right), "{right} of 1000");
    }
}

#[test]
fn it_sees_few_of_the_calls_that_help() {
    let mut view = view("2m 3m 4m 5p 6p 7p E E 3s 4s 8s 8s 1m", false);
    let tile: Tile = "E".parse().unwrap();
    view.phase = HandPhase::Reaction;
    view.turn = TurnContext::reaction(PendingCall { discarder: 1, tile });
    let called = choosing(&view, &[Action::Pass, Action::Pon], Action::Pon);
    assert!((100..300).contains(&called), "{called} of 1000");
}
