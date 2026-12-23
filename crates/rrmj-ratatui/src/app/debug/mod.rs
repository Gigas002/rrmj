//! Debug scenarios (the repository's fixtures): their seat picker and launching one.

#![cfg(feature = "debug-menu")]

use super::{App, Dialog};
use crate::error::AppError;
use crate::screens::resume::{Kind as ResumeKind, Resume};
use rrmj_app::scenarios::ScenarioEntry;
use rrmj_app::{Match, ResumeSetup};
use rrmj_i18n::t;

#[cfg(test)]
mod tests;

impl App {
    pub(super) fn open_debug_seat_picker(&mut self, entry: ScenarioEntry) -> Result<(), AppError> {
        let recording = rrmj_app::recordings::read(&entry.path)?;
        recording.validate().map_err(AppError::Engine)?;
        let setup = ResumeSetup::from_scenario(
            entry,
            recording,
            self.settings.human_seat,
            self.settings.timers(),
        );
        self.dialog = Some(Dialog::Resume(Box::new(Resume::new(
            ResumeKind::Debug,
            setup,
        ))));
        Ok(())
    }

    pub(super) fn confirm_debug_scenario(&mut self, setup: ResumeSetup) -> Result<(), AppError> {
        let human = setup.selected_seat;
        let title = setup.entry.label.clone();
        let timers = self.settings.timers();
        self.open_match(Match::from_recording(&setup.recording, human, timers)?);
        self.status = t!("status-debug", title = title);
        self.settle_loaded_game()
    }
}
