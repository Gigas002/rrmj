use rrmj_core::event::Event;
use rrmj_core::game::{AbortiveDrawKind, RoundWind};
use rrmj_core::hand::{KanForm, MeldKind};
use rrmj_core::tile::Tile;

use super::{SeatNames, describe_event};

fn describe(event: &Event) -> String {
    describe_event(event, SeatNames::new(0, 0))
}

#[test]
fn events_name_their_seats_and_tiles() {
    let tile = Tile::man(3);
    assert_eq!(
        describe(&Event::Drawn { seat: 1, tile }),
        format!("South (Right) drew {tile}")
    );
    assert_eq!(
        describe(&Event::Discarded { seat: 3, tile }),
        format!("North (Left) discarded {tile}")
    );
    assert_eq!(
        describe(&Event::Dealt { dealer: 2 }),
        "Dealt — dealer East (Across)"
    );
}

#[test]
fn hand_starts_and_draws_read_as_words() {
    let started = describe(&Event::HandStarted {
        dealer: 1,
        round_wind: RoundWind::East,
        kyoku: 2,
        honba: 1,
    });
    assert_eq!(
        started,
        "Hand started — East 2, honba 1, dealer East (Right)"
    );
    assert_eq!(
        describe(&Event::AbortiveDraw {
            kind: AbortiveDrawKind::FourWinds
        }),
        "Abortive draw — four winds"
    );
    assert_eq!(
        describe(&Event::Called {
            seat: 0,
            from: 3,
            meld: MeldKind::Kan(KanForm::Open),
            tiles: vec![Tile::man(3); 4],
        }),
        "East (You) called minkan from North (Left) (3m 3m 3m 3m)"
    );
    assert_eq!(
        describe(&Event::GameEnded { scores: [25000; 4] }),
        "Game ended — East (You) 25000, South (Right) 25000, West (Across) 25000, North (Left) 25000"
    );
}
