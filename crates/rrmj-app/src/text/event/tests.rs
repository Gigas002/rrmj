use rrmj_core::event::Event;
use rrmj_core::game::{AbortiveDrawKind, RoundWind};
use rrmj_core::tile::Tile;

use super::describe_event;

#[test]
fn events_name_their_seats_and_tiles() {
    let tile = Tile::man(3);
    assert_eq!(
        describe_event(&Event::Drawn { seat: 1, tile }),
        format!("South drew {tile}")
    );
    assert_eq!(
        describe_event(&Event::Discarded { seat: 3, tile }),
        format!("North discarded {tile}")
    );
    assert_eq!(
        describe_event(&Event::Dealt { dealer: 2 }),
        "Dealt — dealer West"
    );
}

#[test]
fn score_changes_list_only_the_seats_that_moved() {
    assert_eq!(
        describe_event(&Event::ScoresAdjusted {
            deltas: [1500, -1500, 0, 0]
        }),
        "Scores adjusted: East +1500, South -1500"
    );
    assert_eq!(
        describe_event(&Event::ScoresAdjusted { deltas: [0; 4] }),
        "Scores adjusted: no change"
    );
}

#[test]
fn hand_starts_and_draws_read_as_words() {
    let started = describe_event(&Event::HandStarted {
        dealer: 0,
        round_wind: RoundWind::East,
        kyoku: 2,
        honba: 1,
    });
    assert!(started.starts_with("Hand started — "), "{started}");
    assert!(started.ends_with("-2 honba 1, dealer East"), "{started}");
    assert_eq!(
        describe_event(&Event::AbortiveDraw {
            kind: AbortiveDrawKind::FourWinds
        }),
        "Abortive draw — four winds"
    );
    assert_eq!(
        describe_event(&Event::GameEnded { scores: [25000; 4] }),
        "Game ended — final scores [25000, 25000, 25000, 25000]"
    );
}
