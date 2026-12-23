//! Wording every frontend shows about a match, so the terminal and the GUI say the same
//! thing (docs/DECISIONS.md, "Wording every frontend shows lives in rrmj-app"). The texts are
//! `assets/locales/<language>/game.ftl`.

use rrmj_core::ai::Difficulty;
use rrmj_core::game::{AbortiveDrawKind, RoundWind};
use rrmj_core::hand::{KanForm, MeldKind};
use rrmj_core::replay::{GameRecording, GameStatus};
use rrmj_i18n::t;

use crate::decision::{SeatTimer, TimerKind};

mod event;
mod names;
mod outcome;
mod scoring;
#[cfg(test)]
mod tests;
mod ways;

pub use event::describe_event;
pub use names::{SeatNames, Standing};
pub use outcome::{HandResultSummary, summary_from_end_reason, summary_from_events};
pub use scoring::{limit_name, yaku_name};
pub use ways::{way_heading, way_shape, way_worth};

use outcome::win_type;
use scoring::han_lines;

/// A seat's name before a match starts, by the wind it starts as: East, South, West, North.
/// In a match its name changes with the dealer: [`SeatNames`].
pub fn seat_name(seat: usize) -> &'static str {
    match seat {
        0 => t!("wind-east"),
        1 => t!("wind-south"),
        2 => t!("wind-west"),
        3 => t!("wind-north"),
        _ => t!("seat-unknown"),
    }
}

/// A CPU strength's name.
pub fn difficulty_label(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Easy => t!("difficulty-easy"),
        Difficulty::Medium => t!("difficulty-medium"),
        Difficulty::Hard => t!("difficulty-hard"),
    }
}

/// A CPU delay: `instant`, `150 ms`, `1 s`.
pub fn label_cpu(ms: u64) -> String {
    label_ms(ms, t!("delay-none"))
}

/// A turn timer: `off`, `30 s`.
pub fn label_turn(ms: u64) -> String {
    label_ms(ms, t!("timer-off"))
}

/// A response timer: `off`, `5 s`.
pub fn label_response(ms: u64) -> String {
    label_ms(ms, t!("timer-off"))
}

fn label_ms(ms: u64, zero: &str) -> String {
    if ms == 0 {
        zero.into()
    } else if ms >= 1000 && ms.is_multiple_of(1000) {
        t!("seconds", count = ms / 1000)
    } else {
        t!("milliseconds", count = ms)
    }
}

/// A running timer as whole seconds left, rounded up: `turn 28s`, `call 3s`.
pub fn format_decision_timer(timer: SeatTimer) -> String {
    let seconds = timer.remaining_ms.div_ceil(1000);
    match timer.kind {
        TimerKind::Turn => t!("timer-turn", seconds = seconds),
        TimerKind::Response => t!("timer-call", seconds = seconds),
    }
}

/// An abortive draw's name: `nine terminals` ...
pub fn abortive_label(kind: AbortiveDrawKind) -> &'static str {
    match kind {
        AbortiveDrawKind::NineTerminals => t!("abortive-nine-terminals"),
        AbortiveDrawKind::FourWinds => t!("abortive-four-winds"),
        AbortiveDrawKind::FourKongs => t!("abortive-four-kongs"),
        AbortiveDrawKind::FourRiichis => t!("abortive-four-riichis"),
    }
}

/// A meld's kind as the table names it.
pub fn meld_label(kind: MeldKind) -> &'static str {
    match kind {
        MeldKind::Chi => t!("meld-chi"),
        MeldKind::Pon => t!("meld-pon"),
        MeldKind::Kan(KanForm::Open) => t!("meld-open-kan"),
        MeldKind::Kan(KanForm::Closed) => t!("meld-closed-kan"),
    }
}

/// `East 2`: the round and which of its hands.
pub fn hand_label(round_wind: RoundWind, kyoku: u8) -> String {
    t!("hand-label", wind = wind_name(round_wind), number = kyoku)
}

/// A round's wind: `East`.
fn wind_name(wind: RoundWind) -> &'static str {
    match wind {
        RoundWind::East => t!("wind-east"),
        RoundWind::South => t!("wind-south"),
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
    let scores = names.scores(&recording.scores);
    match recording.game_status {
        GameStatus::Finished => {
            t!(
                "recording-finished",
                hands = recording.hand_index,
                scores = scores
            )
        }
        GameStatus::InProgress => {
            t!(
                "recording-in-progress",
                honba = recording.honba,
                scores = scores
            )
        }
    }
}
