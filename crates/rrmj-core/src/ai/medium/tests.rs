use crate::action::Action;
use crate::agent::Agent;
use crate::agent::PlayerView;
use crate::ai::MediumAgent;
use crate::ai::shanten;
use crate::game::RoundWind;
use crate::hand::{Concealed, Hand};
use crate::state::{HandPhase, SEAT_COUNT};
use crate::tile::Tile;

fn empty_view(concealed: Vec<Tile>, phase: HandPhase) -> PlayerView {
    PlayerView {
        seat: 0,
        dealer: 0,
        phase,
        current_actor: 0,
        round_wind: RoundWind::East,
        kyoku: 1,
        honba: 0,
        scores: [25_000; 4],
        own_concealed: concealed,
        seats: std::array::from_fn(|_| crate::agent::SeatView {
            melds: Vec::new(),
            discards: Vec::new(),
            called_discards: Vec::new(),
            riichi: false,
            concealed_count: 0,
        }),
        dora_indicators: Vec::new(),
        table_riichi_sticks: 0,
        turn: crate::agent::TurnContext::idle(),
    }
}

#[test]
fn prefers_discard_that_reduces_shanten() {
    let concealed = vec![
        Tile::pin(2),
        Tile::pin(3),
        Tile::pin(4),
        Tile::pin(5),
        Tile::pin(5),
        Tile::pin(6),
        Tile::pin(7),
        Tile::pin(8),
        Tile::sou(2),
        Tile::sou(3),
        Tile::sou(4),
        Tile::sou(5),
        Tile::sou(5),
        Tile::wind(crate::tile::Wind::East),
    ];
    let view = empty_view(concealed.clone(), HandPhase::Discard);
    let legal: Vec<Action> = view
        .own_concealed
        .iter()
        .copied()
        .map(Action::Discard)
        .collect();

    let hand = Hand::new(crate::hand::Concealed::from_tiles(concealed), vec![]).unwrap();
    let baseline = shanten::evaluate_hand(&hand, &view).ukeire;

    let mut agent = MediumAgent::new(7);
    let choice = agent.decide(&view, &legal);
    let Action::Discard(tile) = choice else {
        panic!("expected discard, got {choice:?}");
    };
    let after = crate::ai::common::hand_without_concealed_tile(&hand, tile).unwrap();
    assert_eq!(
        shanten::shanten_to_tenpai(&after),
        shanten::shanten_to_tenpai(&hand)
    );
    assert!(shanten::evaluate_hand(&after, &view).ukeire >= baseline);
}

#[test]
fn passes_when_pon_reduces_waiting_potential() {
    let concealed = vec![
        Tile::pin(2),
        Tile::pin(3),
        Tile::pin(4),
        Tile::pin(6),
        Tile::pin(7),
        Tile::pin(8),
        Tile::sou(2),
        Tile::sou(3),
        Tile::sou(4),
        Tile::sou(5),
        Tile::sou(5),
        Tile::sou(6),
        Tile::sou(7),
    ];
    let hand = Hand::new(Concealed::from_tiles(concealed.clone()), vec![]).unwrap();
    let called = Tile::sou(5);
    let after = crate::ai::common::simulate_call(&hand, Action::Pon, called).unwrap();
    let mut view = empty_view(concealed, HandPhase::Reaction);
    let strength = |h: &Hand| {
        let strength = shanten::evaluate_hand(h, &view);
        (-strength.shanten, strength.ukeire)
    };
    assert!(
        strength(&after) < strength(&hand),
        "fixture should worsen after pon"
    );

    view.turn = crate::agent::TurnContext::reaction(crate::agent::PendingCall {
        discarder: 1,
        tile: called,
    });

    let legal = [Action::Pass, Action::Pon];
    let mut agent = MediumAgent::new(11);
    assert_eq!(agent.decide(&view, &legal), Action::Pass);
}

#[test]
fn hand_helpers_build_valid_hands() {
    let hand = Hand::new(Concealed::from_tiles(vec![Tile::man(1); 13]), vec![]).unwrap();
    assert_eq!(hand.total_tiles(), 13);
}

#[test]
fn view_has_four_seats() {
    assert_eq!(SEAT_COUNT, 4);
}

/// Chi-ing 4m makes this hand tenpai, but open, with terminals in three suits and no value
/// tile: no yaku, so it could never win. Calls were judged on shanten alone, so the agent
/// took it, and the CPUs reached tenpai on hands they could not finish.
#[test]
fn a_call_that_leaves_no_yaku_is_passed() {
    let concealed = vec![
        Tile::man(2),
        Tile::man(3),
        Tile::man(5),
        Tile::man(6),
        Tile::man(7),
        Tile::pin(1),
        Tile::pin(2),
        Tile::pin(3),
        Tile::pin(9),
        Tile::sou(9),
        Tile::sou(9),
        Tile::sou(1),
        Tile::sou(1),
    ];
    let mut view = empty_view(concealed, HandPhase::Reaction);
    view.turn = crate::agent::TurnContext::reaction(crate::agent::PendingCall {
        discarder: 3,
        tile: Tile::man(4),
    });
    let chi = Action::Chi {
        tiles: [Tile::man(2), Tile::man(3), Tile::man(4)],
    };
    let mut agent = MediumAgent::new(11);
    assert_eq!(agent.decide(&view, &[Action::Pass, chi]), Action::Pass);
}

#[test]
fn a_value_pon_keeps_a_yaku() {
    use crate::tile::Dragon;
    let red = Tile::dragon(Dragon::Red);
    let concealed = vec![
        red,
        red,
        Tile::man(1),
        Tile::man(2),
        Tile::man(3),
        Tile::pin(1),
        Tile::pin(2),
        Tile::pin(3),
        Tile::sou(9),
        Tile::sou(9),
        Tile::sou(1),
        Tile::sou(2),
        Tile::man(9),
    ];
    let mut view = empty_view(concealed, HandPhase::Reaction);
    view.turn = crate::agent::TurnContext::reaction(crate::agent::PendingCall {
        discarder: 2,
        tile: red,
    });
    let mut agent = MediumAgent::new(11);
    assert_eq!(
        agent.decide(&view, &[Action::Pass, Action::Pon]),
        Action::Pon
    );
}
