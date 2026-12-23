use super::has_yaku_path;
use crate::hand::{Concealed, Hand, Meld};
use crate::tile::{Dragon, Tile, Wind};

/// Seat 1, dealer 0 (so seat 1 sits South), in the East round.
fn view() -> crate::agent::PlayerView {
    crate::agent::PlayerView {
        seat: 1,
        dealer: 0,
        phase: crate::state::HandPhase::Reaction,
        current_actor: 0,
        round_wind: crate::game::RoundWind::East,
        kyoku: 1,
        honba: 0,
        scores: [25_000; 4],
        own_concealed: Vec::new(),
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

fn open(meld: Meld, concealed: Vec<Tile>) -> Hand {
    Hand::new(Concealed::from_tiles(concealed), vec![meld]).unwrap()
}

fn pon(tile: Tile) -> Meld {
    Meld::pon([tile, tile, tile], tile).unwrap()
}

fn chi(a: Tile, b: Tile, c: Tile) -> Meld {
    Meld::chi([a, b, c], a).unwrap()
}

#[test]
fn a_closed_hand_always_has_one() {
    let hand = Hand::new(Concealed::from_tiles(vec![Tile::man(1); 13]), vec![]).unwrap();
    assert!(has_yaku_path(&hand, &view()));
}

#[test]
fn a_dragon_or_the_seat_or_round_wind_pon_is_one() {
    let rest = vec![Tile::man(1), Tile::pin(9), Tile::sou(1), Tile::man(9)];
    assert!(has_yaku_path(
        &open(pon(Tile::dragon(Dragon::White)), rest.clone()),
        &view()
    ));
    // Seat 1 with dealer 0 sits South; the round is East.
    assert!(has_yaku_path(
        &open(pon(Tile::wind(Wind::South)), rest.clone()),
        &view()
    ));
    assert!(has_yaku_path(
        &open(pon(Tile::wind(Wind::East)), rest.clone()),
        &view()
    ));
    // A guest wind is no yaku; these strays rule out a flush too.
    let spread = vec![
        Tile::man(1),
        Tile::pin(9),
        Tile::sou(1),
        Tile::pin(5),
        Tile::sou(5),
    ];
    assert!(!has_yaku_path(
        &open(pon(Tile::wind(Wind::West)), spread),
        &view()
    ));
}

#[test]
fn simples_with_at_most_one_outside_tile_are_tanyao() {
    let meld = chi(Tile::man(2), Tile::man(3), Tile::man(4));
    let one_out = vec![Tile::pin(5), Tile::pin(6), Tile::sou(4), Tile::man(9)];
    let two_out = vec![Tile::pin(5), Tile::pin(1), Tile::sou(4), Tile::man(9)];
    assert!(has_yaku_path(&open(meld.clone(), one_out), &view()));
    assert!(!has_yaku_path(&open(meld, two_out), &view()));
}

#[test]
fn one_suit_and_honors_with_two_strays_at_most_is_a_flush() {
    let meld = chi(Tile::sou(1), Tile::sou(2), Tile::sou(3));
    let flush = vec![
        Tile::sou(9),
        Tile::sou(9),
        Tile::wind(Wind::North),
        Tile::man(1),
    ];
    let mixed = vec![Tile::sou(9), Tile::pin(9), Tile::pin(1), Tile::man(1)];
    assert!(has_yaku_path(&open(meld.clone(), flush), &view()));
    assert!(!has_yaku_path(&open(meld, mixed), &view()));
}
