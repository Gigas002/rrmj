//! Wording every frontend shows about a match, so the terminal and the GUI say the same
//! thing (docs/DECISIONS.md, "Wording every frontend shows lives in rrmj-app").

use rrmj_core::ai::Difficulty;
use rrmj_core::game::AbortiveDrawKind;
use rrmj_core::replay::{GameRecording, GameStatus};

use crate::decision::{SeatTimer, TimerKind};

mod event;
mod outcome;
#[cfg(test)]
mod tests;

pub use event::describe_event;
pub use outcome::{HandResultSummary, summary_from_end_reason, summary_from_events};

/// A seat's name by its starting wind: East, South, West, North.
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

/// `East +1500, South -1500`: the seats whose score changed; `no change` when none did.
pub fn deltas_text(deltas: &[i32; 4]) -> String {
    let parts: Vec<String> = deltas
        .iter()
        .enumerate()
        .filter(|(_, delta)| **delta != 0)
        .map(|(seat, delta)| format!("{} {delta:+}", seat_name(seat)))
        .collect();
    if parts.is_empty() {
        "no change".into()
    } else {
        parts.join(", ")
    }
}

/// A recording's name in a list: its title, or the round and hand it was saved in.
pub fn recording_label(recording: &GameRecording) -> String {
    recording.meta.title.clone().unwrap_or_else(|| {
        format!(
            "Round {} · kyoku {}",
            recording.round_wind.as_str(),
            recording.kyoku
        )
    })
}

/// Where a recorded match stands: the final scores of a finished one, the dealer, honba
/// and scores of a saved one.
pub fn recording_detail(recording: &GameRecording) -> String {
    match recording.game_status {
        GameStatus::Finished => format!(
            "{} hands · final {:?}",
            recording.hand_index, recording.scores
        ),
        GameStatus::InProgress => format!(
            "East seat {} · honba {} · scores {:?}",
            recording.dealer, recording.honba, recording.scores
        ),
    }
}
