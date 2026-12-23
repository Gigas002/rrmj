//! What an engine event says, in one line: the status bar and the replay log.

use rrmj_core::event::Event;
use rrmj_i18n::t;

use super::{SeatNames, abortive_label, hand_label, meld_label};

#[cfg(test)]
mod tests;

/// Short human-readable description of an engine event for the status bar and replay log.
/// `names` are the seats' names before it.
pub fn describe_event(event: &Event, names: SeatNames) -> String {
    let names = names.after(event);
    let name = |seat: &usize| names.name(*seat);
    match event {
        Event::Dealt { dealer } => t!("event-dealt", dealer = name(dealer)),
        Event::Drawn { seat, tile } => {
            t!("event-drew", seat = name(seat), tile = tile.to_string())
        }
        Event::Discarded { seat, tile } => {
            t!(
                "event-discarded",
                seat = name(seat),
                tile = tile.to_string()
            )
        }
        Event::RiichiDeclared { seat, discard } => {
            t!(
                "event-riichi",
                seat = name(seat),
                tile = discard.to_string()
            )
        }
        Event::Called {
            seat,
            from,
            meld,
            tiles,
        } => {
            let tiles: Vec<String> = tiles.iter().map(ToString::to_string).collect();
            t!(
                "event-called",
                seat = name(seat),
                meld = meld_label(*meld),
                from = name(from),
                tiles = tiles.join(" ")
            )
        }
        Event::DoraRevealed { tile } => t!("event-dora", tile = tile.to_string()),
        Event::RinshanDrawn { seat, tile } => {
            t!(
                "event-dead-wall",
                seat = name(seat),
                tile = tile.to_string()
            )
        }
        Event::KakanDeclared { seat, tile, .. } => {
            t!("event-kakan", seat = name(seat), tile = tile.to_string())
        }
        Event::Won { seat, scoring } => t!(
            "event-won",
            seat = name(seat),
            han = scoring.han,
            fu = scoring.fu
        ),
        Event::ScoresAdjusted { deltas } => {
            t!("event-scores", changes = names.deltas(deltas))
        }
        Event::ExhaustiveDraw { deltas, .. } => {
            t!("event-exhaustive-draw", changes = names.deltas(deltas))
        }
        Event::HandStarted {
            dealer,
            round_wind,
            kyoku,
            honba,
        } => t!(
            "event-hand-started",
            hand = hand_label(*round_wind, *kyoku),
            honba = *honba,
            dealer = name(dealer)
        ),
        Event::AbortiveDraw { kind } => {
            t!("event-abortive-draw", kind = abortive_label(*kind))
        }
        Event::GameEnded { scores } => {
            t!("event-game-ended", standings = names.scores(scores))
        }
    }
}
