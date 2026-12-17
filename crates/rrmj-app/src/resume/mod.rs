//! Resuming a save or starting a scenario: which seat the human takes, and the pacing.

use rrmj_core::ai::GameSetup;
use rrmj_core::replay::GameRecording;

use crate::prefs::Timers;
use crate::recordings::RecordingEntry;
use crate::scenarios::ScenarioEntry;

#[cfg(test)]
mod tests;

/// A recording about to be played on: the seat and pacing it was saved with, as defaults
/// the player may change.
#[derive(Debug, Clone)]
pub struct ResumeSetup {
    /// The recording's listing.
    pub entry: RecordingEntry,
    /// The recording.
    pub recording: GameRecording,
    /// The human's seat when it was saved.
    pub saved_human_seat: usize,
    /// The seat the human takes now.
    pub selected_seat: usize,
    /// The pacing from now on.
    pub timers: Timers,
}

impl ResumeSetup {
    /// The setup for a saved game; what the recording doesn't store comes from `fallback`.
    pub fn new(
        entry: RecordingEntry,
        recording: GameRecording,
        fallback_human_seat: usize,
        fallback: Timers,
    ) -> Self {
        let saved_human_seat = recording.human_seat.unwrap_or(fallback_human_seat) % 4;
        let timers = Timers::new(
            recording
                .cpu_step_delay_ms
                .unwrap_or(fallback.cpu_step_delay_ms),
            recording.turn_timer_ms.unwrap_or(fallback.turn_timer_ms),
            recording
                .response_timer_ms
                .unwrap_or(fallback.response_timer_ms),
        );
        Self {
            entry,
            recording,
            saved_human_seat,
            selected_seat: saved_human_seat,
            timers,
        }
    }

    /// The setup for a scenario: its title and description stand for a save's label and
    /// detail.
    pub fn from_scenario(
        entry: ScenarioEntry,
        recording: GameRecording,
        fallback_human_seat: usize,
        fallback: Timers,
    ) -> Self {
        let entry = RecordingEntry {
            path: entry.path,
            recording_id: entry.id,
            label: entry.title,
            detail: entry.description,
        };
        Self::new(entry, recording, fallback_human_seat, fallback)
    }

    /// Whether the human takes the seat it was saved in.
    pub fn using_saved_seat(&self) -> bool {
        self.selected_seat == self.saved_human_seat
    }

    /// Moves the human to the next seat.
    pub fn cycle_seat(&mut self) {
        self.selected_seat = (self.selected_seat + 1) % 4;
    }

    /// The engine's setup, with the human in the selected seat.
    pub fn game_setup(&self) -> GameSetup {
        self.recording
            .game_setup()
            .with_human_seat(self.selected_seat)
    }
}
