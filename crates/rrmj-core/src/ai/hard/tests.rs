use crate::action::Action;
use crate::agent::{Agent, PlayerView, SeatView};
use crate::ai::HardAgent;
use crate::ai::defense::{SAFETY_MAX, tile_safety};
use crate::ai::shanten::shanten_to_tenpai;
use crate::game::RoundWind;
use crate::hand::{Concealed, Hand};
use crate::state::HandPhase;
use crate::tile::Tile;

fn view_with_riichi_opponent(concealed: Vec<Tile>, opponent_discards: Vec<Tile>) -> PlayerView {
    let mut seats = std::array::from_fn(|_| SeatView {
        melds: Vec::new(),
        discards: Vec::new(),
        called_discards: Vec::new(),
        riichi: false,
        concealed_count: 0,
    });
    seats[1].riichi = true;
    seats[1].discards = opponent_discards;
    seats[0].concealed_count = concealed.len();

    PlayerView {
        seat: 0,
        dealer: 0,
        phase: HandPhase::Discard,
        current_actor: 0,
        round_wind: RoundWind::East,
        kyoku: 1,
        honba: 0,
        scores: [25_000; 4],
        own_concealed: concealed,
        seats,
        dora_indicators: Vec::new(),
        table_riichi_sticks: 0,
        turn: crate::agent::TurnContext::idle(),
    }
}

#[test]
fn genbutsu_tile_is_max_safety() {
    let tile = Tile::man(1);
    let view = view_with_riichi_opponent(
        vec![tile, Tile::man(2), Tile::man(3), Tile::man(4)],
        vec![tile, tile, tile],
    );
    assert_eq!(tile_safety(&view, tile), SAFETY_MAX);
}

/// A discard that someone called is gone from the river, but still makes its player furiten.
#[test]
fn a_called_discard_is_as_safe_as_one_in_the_river() {
    let tile = Tile::pin(5);
    let mut view = view_with_riichi_opponent(vec![tile, Tile::man(2)], Vec::new());
    assert!(tile_safety(&view, tile) < SAFETY_MAX);
    view.seats[1].called_discards = vec![tile];
    assert_eq!(tile_safety(&view, tile), SAFETY_MAX);
}

#[test]
fn prefers_safer_discard_under_riichi_pressure() {
    let view = view_with_riichi_opponent(
        vec![
            Tile::man(1),
            Tile::man(2),
            Tile::man(4),
            Tile::pin(2),
            Tile::pin(4),
            Tile::pin(6),
            Tile::pin(8),
            Tile::sou(1),
            Tile::sou(3),
            Tile::sou(5),
            Tile::sou(7),
            Tile::sou(9),
            Tile::wind(crate::tile::Wind::East),
            Tile::wind(crate::tile::Wind::South),
        ],
        vec![Tile::pin(5)],
    );
    let legal: Vec<Action> = view
        .own_concealed
        .iter()
        .copied()
        .map(Action::Discard)
        .collect();
    let mut agent = HardAgent::new(3);
    let choice = agent.decide(&view, &legal);
    let Action::Discard(tile) = choice else {
        panic!("expected discard, got {choice:?}");
    };
    assert!(tile_safety(&view, tile) >= tile_safety(&view, Tile::pin(2)));
}

#[test]
fn declares_riichi_when_tenpai_and_safe_to_do_so() {
    let concealed = vec![
        Tile::man(2),
        Tile::man(3),
        Tile::man(4),
        Tile::pin(3),
        Tile::pin(4),
        Tile::pin(5),
        Tile::sou(6),
        Tile::sou(7),
        Tile::sou(8),
        Tile::sou(9),
        Tile::sou(9),
        Tile::sou(9),
        Tile::pin(2),
        Tile::pin(2),
    ];
    let view = PlayerView {
        seat: 0,
        dealer: 0,
        phase: HandPhase::Discard,
        current_actor: 0,
        round_wind: RoundWind::East,
        kyoku: 1,
        honba: 0,
        scores: [25_000; 4],
        own_concealed: concealed,
        seats: std::array::from_fn(|_| SeatView {
            melds: Vec::new(),
            discards: Vec::new(),
            called_discards: Vec::new(),
            riichi: false,
            concealed_count: 0,
        }),
        dora_indicators: Vec::new(),
        table_riichi_sticks: 0,
        turn: crate::agent::TurnContext::idle(),
    };
    let legal: Vec<Action> = view
        .own_concealed
        .iter()
        .copied()
        .flat_map(|tile| [Action::Discard(tile), Action::Riichi { discard: tile }])
        .collect();
    let mut agent = HardAgent::new(8);
    let choice = agent.decide(&view, &legal);
    assert!(
        matches!(choice, Action::Riichi { .. }),
        "expected riichi at tenpai, got {choice:?}"
    );
}

#[test]
fn accepts_pon_when_shanten_improves() {
    let concealed = vec![
        Tile::man(1),
        Tile::man(2),
        Tile::man(3),
        Tile::pin(4),
        Tile::pin(5),
        Tile::pin(6),
        Tile::sou(7),
        Tile::sou(8),
        Tile::sou(9),
        Tile::wind(crate::tile::Wind::East),
        Tile::wind(crate::tile::Wind::East),
        Tile::wind(crate::tile::Wind::South),
        Tile::wind(crate::tile::Wind::South),
    ];
    let hand = Hand::new(Concealed::from_tiles(concealed.clone()), vec![]).unwrap();
    let called = Tile::wind(crate::tile::Wind::East);
    let after = crate::ai::common::simulate_call(&hand, Action::Pon, called).unwrap();
    assert!(
        shanten_to_tenpai(&after) < shanten_to_tenpai(&hand),
        "pon fixture should improve shanten"
    );

    let mut view = PlayerView {
        seat: 0,
        dealer: 0,
        phase: HandPhase::Reaction,
        current_actor: 1,
        round_wind: RoundWind::East,
        kyoku: 1,
        honba: 0,
        scores: [25_000; 4],
        own_concealed: concealed,
        seats: std::array::from_fn(|_| SeatView {
            melds: Vec::new(),
            discards: Vec::new(),
            called_discards: Vec::new(),
            riichi: false,
            concealed_count: 0,
        }),
        dora_indicators: Vec::new(),
        table_riichi_sticks: 0,
        turn: crate::agent::TurnContext::reaction(crate::agent::PendingCall {
            discarder: 1,
            tile: called,
        }),
    };
    view.seats[0].concealed_count = view.own_concealed.len();

    let legal = [Action::Pass, Action::Pon];
    let mut agent = HardAgent::new(11);
    assert_eq!(agent.decide(&view, &legal), Action::Pon);
}

#[test]
fn hand_fixture_builds() {
    let hand = Hand::new(Concealed::from_tiles(vec![Tile::man(1); 13]), vec![]).unwrap();
    assert_eq!(hand.total_tiles(), 13);
}

/// Seat 1 is in riichi and discarded 5p: our 5p is genbutsu and can't deal in to it. 2m
/// has two copies in another river but may be seat 1's wait. Safety only counted visible
/// copies, so 2m (three seen) scored 70 and 5p (two seen) 20: a folding agent threw 2m.
#[test]
fn a_folding_agent_throws_genbutsu_first() {
    let concealed = vec![
        Tile::man(2),
        Tile::man(5),
        Tile::man(9),
        Tile::pin(5),
        Tile::pin(1),
        Tile::sou(3),
        Tile::sou(7),
        Tile::sou(9),
        Tile::man(8),
        Tile::pin(8),
        Tile::sou(1),
        Tile::man(1),
        Tile::pin(9),
        Tile::sou(5),
    ];
    let mut view = view_with_riichi_opponent(concealed.clone(), vec![Tile::pin(5)]);
    view.seats[2].discards = vec![Tile::man(2), Tile::man(2)];
    assert_eq!(tile_safety(&view, Tile::pin(5)), SAFETY_MAX);
    assert!(tile_safety(&view, Tile::man(2)) < SAFETY_MAX);

    let legal: Vec<Action> = concealed.iter().map(|t| Action::Discard(*t)).collect();
    let mut agent = HardAgent::new(1);
    assert_eq!(agent.decide(&view, &legal), Action::Discard(Tile::pin(5)));
}

/// Against two players in riichi, a tile is only as safe as it is against the more
/// dangerous one: genbutsu to one of them isn't safe from the other.
#[test]
fn safety_is_the_worst_against_any_riichi_player() {
    let mut view = view_with_riichi_opponent(vec![Tile::pin(5)], vec![Tile::pin(5)]);
    assert_eq!(tile_safety(&view, Tile::pin(5)), SAFETY_MAX);
    view.seats[3].riichi = true;
    view.seats[3].discards = vec![Tile::sou(9)];
    assert!(tile_safety(&view, Tile::pin(5)) < SAFETY_MAX);
}

fn tiles(text: &str) -> Vec<Tile> {
    let mut tiles = Vec::new();
    for group in text.split(' ') {
        let (ranks, suit) = group.split_at(group.len() - 1);
        for rank in ranks.bytes().map(|digit| digit - b'0') {
            tiles.push(match suit {
                "m" => Tile::man(rank),
                "p" => Tile::pin(rank),
                _ => Tile::sou(rank),
            });
        }
    }
    tiles
}

fn discards(view: &PlayerView) -> Vec<Action> {
    let own = view.own_concealed.iter().copied();
    own.map(Action::Discard).collect()
}

/// Either 1s or 9s can go, the hand as fast without either: the one that is dora stays.
#[test]
fn keeps_the_dora_of_two_equal_discards() {
    let mut view = view_with_riichi_opponent(tiles("234m 456m 23p 78p 55s 19s"), Vec::new());
    view.seats[1].riichi = false;
    for (indicator, goes) in [(9, 9), (8, 1)] {
        view.dora_indicators = vec![Tile::sou(indicator)];
        for seed in 0..8 {
            let choice = HardAgent::new(seed).decide(&view, &discards(&view));
            assert_eq!(choice, Action::Discard(Tile::sou(goes)));
        }
    }
}

/// One tile from tenpai against a riichi: a cheap hand breaks up for the safe 5p, one with
/// two dora goes on with the useless 1s.
#[test]
fn folds_a_cheap_hand_against_a_riichi_and_pushes_a_good_one() {
    let mut view = view_with_riichi_opponent(tiles("234m 456m 45p 78p 55s 19s"), tiles("5p"));
    let choice = HardAgent::new(3).decide(&view, &discards(&view));
    assert_eq!(choice, Action::Discard(Tile::pin(5)));

    view.dora_indicators = vec![Tile::sou(4)];
    let choice = HardAgent::new(3).decide(&view, &discards(&view));
    assert!(
        matches!(choice, Action::Discard(tile) if [Tile::sou(1), Tile::sou(9)].contains(&tile)),
        "{choice:?}"
    );
}

/// An open hand can't fold: against a riichi a call must reach tenpai.
#[test]
fn calls_against_a_riichi_only_into_tenpai() {
    let call = |concealed: &str, riichi: bool| {
        let mut view = view_with_riichi_opponent(tiles(concealed), Vec::new());
        view.seats[1].riichi = riichi;
        view.phase = HandPhase::Reaction;
        view.turn = crate::agent::TurnContext::reaction(crate::agent::PendingCall {
            discarder: 3,
            tile: Tile::man(5),
        });
        HardAgent::new(3).decide(&view, &[Action::Pass, Action::Pon])
    };
    let far = "55m 234p 46p 57s 33s 88s";
    assert_eq!(call(far, false), Action::Pon);
    assert_eq!(call(far, true), Action::Pass);
    assert_eq!(call("55m 234p 567p 46s 333s", true), Action::Pon);
}
