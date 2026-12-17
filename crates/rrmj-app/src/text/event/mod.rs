//! What an engine event says, in one line: the status bar and the replay log.

use rrmj_core::event::Event;

use super::{abortive_label, deltas_text, seat_name};

#[cfg(test)]
mod tests;

/// Short human-readable description of an engine event for the status bar and replay log.
pub fn describe_event(event: &Event) -> String {
    match event {
        Event::Dealt { dealer } => format!("Dealt — dealer {}", seat_name(*dealer)),
        Event::Drawn { seat, tile } => format!("{} drew {tile}", seat_name(*seat)),
        Event::Discarded { seat, tile } => format!("{} discarded {tile}", seat_name(*seat)),
        Event::RiichiDeclared { seat, discard } => {
            format!("{} declared riichi on {discard}", seat_name(*seat))
        }
        Event::Called {
            seat,
            from,
            meld,
            tiles,
        } => format!(
            "{} called {:?} from {} ({})",
            seat_name(*seat),
            meld,
            seat_name(*from),
            tiles
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        ),
        Event::DoraRevealed { tile } => format!("Dora revealed — indicator {tile}"),
        Event::RinshanDrawn { seat, tile } => format!("{} rinshan {tile}", seat_name(*seat)),
        Event::KakanDeclared {
            seat,
            meld_index,
            tile,
        } => format!(
            "{} added kan on meld {meld_index} ({tile})",
            seat_name(*seat)
        ),
        Event::Won { seat, scoring } => {
            format!(
                "{} won — {} han {} fu",
                seat_name(*seat),
                scoring.han,
                scoring.fu
            )
        }
        Event::ScoresAdjusted { deltas } => format!("Scores adjusted: {}", deltas_text(deltas)),
        Event::ExhaustiveDraw { deltas, .. } => {
            format!("Exhaustive draw: {}", deltas_text(deltas))
        }
        Event::HandStarted {
            dealer,
            round_wind,
            kyoku,
            honba,
        } => format!(
            "Hand started — {}-{} honba {}, dealer {}",
            round_wind.as_str(),
            kyoku,
            honba,
            seat_name(*dealer)
        ),
        Event::AbortiveDraw { kind } => {
            format!("Abortive draw — {}", abortive_label(*kind))
        }
        Event::GameEnded { scores } => format!("Game ended — final scores {scores:?}"),
    }
}
