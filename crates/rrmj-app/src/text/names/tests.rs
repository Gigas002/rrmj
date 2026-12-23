use rrmj_core::game::RoundWind;

use super::*;

/// The names were the starting winds all match long, so the table called a dealer "South"
/// while its own tiles and the seat wind yaku said East.
#[test]
fn the_winds_move_with_the_dealer_and_the_places_stay() {
    let names = SeatNames::new(0, 1);
    let all = |names: SeatNames| [0, 1, 2, 3].map(|seat| names.name(seat));
    assert_eq!(
        all(names),
        [
            "East (Left)",
            "South (You)",
            "West (Right)",
            "North (Across)"
        ]
    );
    let next = names.after(&Event::HandStarted {
        dealer: 1,
        round_wind: RoundWind::East,
        kyoku: 2,
        honba: 0,
    });
    assert_eq!(
        all(next),
        [
            "North (Left)",
            "East (You)",
            "South (Right)",
            "West (Across)"
        ]
    );
    assert_eq!(next.after(&Event::GameEnded { scores: [0; 4] }), next);
}

#[test]
fn standings_go_by_score_then_by_seat() {
    let standings = SeatNames::new(0, 1).standings(&[20_000, 30_000, 30_000, 20_000]);
    let order: Vec<(usize, &str)> = standings
        .iter()
        .map(|s| (s.place, s.name.as_str()))
        .collect();
    assert_eq!(
        order,
        [
            (1, "South (You)"),
            (2, "West (Right)"),
            (3, "East (Left)"),
            (4, "North (Across)"),
        ]
    );
}

#[test]
fn deltas_list_only_the_seats_that_moved() {
    let names = SeatNames::new(0, 0);
    assert_eq!(
        names.deltas(&[1500, -1500, 0, 0]),
        "East (You) +1500, South (Right) -1500"
    );
    assert_eq!(names.deltas(&[0; 4]), "no change");
}
