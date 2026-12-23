//! Wording every frontend shows about a match, so the terminal and the GUI say the same
//! thing (docs/DECISIONS.md, "Wording every frontend shows lives in rrmj-app").

use rrmj_core::ai::Difficulty;
use rrmj_core::game::{AbortiveDrawKind, RoundWind};
use rrmj_core::hand::{KanForm, MeldKind};
use rrmj_core::replay::{GameRecording, GameStatus};

use crate::decision::{SeatTimer, TimerKind};

mod event;
mod names;
mod outcome;
#[cfg(test)]
mod tests;

pub use event::describe_event;
pub use names::{SeatNames, Standing};
pub use outcome::{HandResultSummary, summary_from_end_reason, summary_from_events};

/// A seat's name before a match starts, by the wind it starts as: East, South, West, North.
/// In a match its name changes with the dealer: [`SeatNames`].
pub fn seat_name(seat: usize) -> &'static str {
    match seat {
        0 => "East",
        1 => "South",
        2 => "West",
        3 => "North",
        _ => "Seat",
    }
}

/// A CPU strength's name.
pub const fn difficulty_label(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Easy => "Easy",
        Difficulty::Medium => "Medium",
        Difficulty::Hard => "Hard",
    }
}

/// A CPU delay: `instant`, `150 ms`, `1 s`.
pub fn label_cpu(ms: u64) -> String {
    label_ms(ms, "instant")
}

/// A turn timer: `off`, `30 s`.
pub fn label_turn(ms: u64) -> String {
    label_ms(ms, "off")
}

/// A response timer: `off`, `5 s`.
pub fn label_response(ms: u64) -> String {
    label_ms(ms, "off")
}

fn label_ms(ms: u64, zero: &str) -> String {
    if ms == 0 {
        zero.into()
    } else if ms >= 1000 && ms.is_multiple_of(1000) {
        format!("{} s", ms / 1000)
    } else {
        format!("{ms} ms")
    }
}

/// A running timer as whole seconds left, rounded up: `turn 28s`, `call 3s`.
pub fn format_decision_timer(timer: SeatTimer) -> String {
    let secs = timer.remaining_ms.div_ceil(1000);
    let label = match timer.kind {
        TimerKind::Turn => "turn",
        TimerKind::Response => "call",
    };
    format!("{label} {secs}s")
}

/// An abortive draw's name: `nine terminals` ...
pub fn abortive_label(kind: AbortiveDrawKind) -> &'static str {
    match kind {
        AbortiveDrawKind::NineTerminals => "nine terminals",
        AbortiveDrawKind::FourWinds => "four winds",
        AbortiveDrawKind::FourKongs => "four kongs",
        AbortiveDrawKind::FourRiichis => "four riichis",
    }
}

/// A meld's kind as the table names it.
pub fn meld_label(kind: MeldKind) -> &'static str {
    match kind {
        MeldKind::Chi => "chi",
        MeldKind::Pon => "pon",
        MeldKind::Kan(KanForm::Open) => "minkan",
        MeldKind::Kan(KanForm::Closed) => "ankan",
    }
}

/// `East 2`: the round and which of its hands.
pub fn hand_label(round_wind: RoundWind, kyoku: u8) -> String {
    format!("{} {kyoku}", wind_name(round_wind))
}

/// A round's wind: `East`.
fn wind_name(wind: RoundWind) -> &'static str {
    match wind {
        RoundWind::East => "East",
        RoundWind::South => "South",
    }
}

/// A recording's name in a list: its title, or the round and hand it was saved in.
pub fn recording_label(recording: &GameRecording) -> String {
    recording
        .meta
        .title
        .clone()
        .unwrap_or_else(|| hand_label(recording.round_wind, recording.kyoku))
}

/// Where a recorded match stands: the final scores of a finished one, the honba and the
/// scores of a saved one, seen from its human seat.
pub fn recording_detail(recording: &GameRecording) -> String {
    let names = SeatNames::new(recording.dealer, recording.human_seat.unwrap_or(0));
    let scores: Vec<String> = names
        .standings(&recording.scores)
        .iter()
        .map(|standing| format!("{} {}", standing.name, standing.score))
        .collect();
    let scores = scores.join(", ");
    match recording.game_status {
        GameStatus::Finished => format!("{} hands · {scores}", recording.hand_index),
        GameStatus::InProgress => format!("honba {} · {scores}", recording.honba),
    }
}
