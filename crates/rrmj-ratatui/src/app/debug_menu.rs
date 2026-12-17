#![cfg(feature = "debug-menu")]

use super::{App, Dialog, Screen, TableMode};
use crate::error::AppError;
use crate::screens::resume::{Kind as ResumeKind, Resume};
use rrmj_app::ResumeSetup;
use rrmj_app::scenarios::ScenarioEntry;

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
        self.session = Some(rrmj_app::Match::from_recording(
            &setup.recording,
            human,
            self.settings.timers(),
        )?);
        self.table_mode = TableMode::Normal;
        self.tile_index = 0;
        self.hand_result = None;
        self.game_summary = None;
        self.screen = Screen::Table;
        self.status = format!("Debug: {title}");
        self.settle_loaded_game()
    }
}
