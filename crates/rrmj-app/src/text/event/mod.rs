//! What an engine event says, in one line: the status bar and the replay log.

use rrmj_core::event::Event;

use super::{SeatNames, abortive_label, hand_label, meld_label};

#[cfg(test)]
mod tests;

/// Short human-readable description of an engine event for the status bar and replay log.
/// `names` are the seats' names before it.
pub fn describe_event(event: &Event, names: SeatNames) -> String {
    let names = names.after(event);
    match event {
        Event::Dealt { dealer } => format!("Dealt — dealer {}", names.name(*dealer)),
        Event::Drawn { seat, tile } => format!("{} drew {tile}", names.name(*seat)),
        Event::Discarded { seat, tile } => format!("{} discarded {tile}", names.name(*seat)),
        Event::RiichiDeclared { seat, discard } => {
            format!("{} declared riichi on {discard}", names.name(*seat))
        }
        Event::Called {
            seat,
            from,
            meld,
            tiles,
        } => format!(
            "{} called {} from {} ({})",
            names.name(*seat),
            meld_label(*meld),
            names.name(*from),
            tiles
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        ),
        Event::DoraRevealed { tile } => format!("Dora revealed — indicator {tile}"),
        Event::RinshanDrawn { seat, tile } => {
            format!("{} drew {tile} from the dead wall", names.name(*seat))
        }
        Event::KakanDeclared { seat, tile, .. } => {
            format!("{} added {tile} to a pon (kakan)", names.name(*seat))
        }
        Event::Won { seat, scoring } => {
            format!(
                "{} won — {} han {} fu",
                names.name(*seat),
                scoring.han,
                scoring.fu
            )
        }
        Event::ScoresAdjusted { deltas } => format!("Scores adjusted: {}", names.deltas(deltas)),
        Event::ExhaustiveDraw { deltas, .. } => {
            format!("Exhaustive draw: {}", names.deltas(deltas))
        }
        Event::HandStarted {
            dealer,
            round_wind,
            kyoku,
            honba,
        } => format!(
            "Hand started — {}, honba {honba}, dealer {}",
            hand_label(*round_wind, *kyoku),
            names.name(*dealer)
        ),
        Event::AbortiveDraw { kind } => {
            format!("Abortive draw — {}", abortive_label(*kind))
        }
        Event::GameEnded { scores } => {
            let standings: Vec<String> = names
                .standings(scores)
                .iter()
                .map(|standing| format!("{} {}", standing.name, standing.score))
                .collect();
            format!("Game ended — {}", standings.join(", "))
        }
    }
}
