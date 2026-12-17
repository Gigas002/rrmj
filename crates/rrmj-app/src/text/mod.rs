//! Wording every frontend shows about a match, so the terminal and the GUI say the same
//! thing (docs/DECISIONS.md, "Wording every frontend shows lives in rrmj-app").

use rrmj_core::replay::{GameRecording, GameStatus};

#[cfg(test)]
mod tests;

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
