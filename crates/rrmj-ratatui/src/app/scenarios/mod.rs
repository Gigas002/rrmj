//! Scenarios: the seat picker for one, importing one from a path, launching it.

use super::{App, Dialog, Menu, Screen};
use crate::error::AppError;
use crate::screens::path_prompt::{self, PathPrompt, Purpose};
use crate::screens::resume::{Kind as ResumeKind, Resume};
use crate::screens::scenarios::Source;
use rrmj_app::ResumeSetup;
use rrmj_app::scenarios::{self, ScenarioEntry};

#[cfg(test)]
mod tests;

impl App {
    /// Opens the prompt for a scenario file to import into `source`'s list.
    pub(super) fn open_import_scenario(&mut self, source: Source) {
        let dir = match &source {
            Source::Player(dir) => dir.clone(),
            #[cfg(feature = "debug-menu")]
            Source::Debug => crate::paths::bundled_debug_scenarios_dir(),
        };
        let prompt = PathPrompt::new(Purpose::Import, &dir.join("import.rrmj.json"));
        self.dialog = Some(Dialog::Import { prompt, source });
    }

    /// Acts on what the import prompt for `source` asks for: a scenario that loads is
    /// copied into the player's directory (not the repository's) and its seat picker
    /// opens; one that doesn't leaves the prompt open with the error.
    pub(super) fn import_scenario(
        &mut self,
        outcome: path_prompt::Outcome,
        source: Source,
    ) -> Result<(), AppError> {
        let path = match outcome {
            path_prompt::Outcome::Stay => return Ok(()),
            path_prompt::Outcome::Cancel => {
                self.dialog = None;
                return Ok(());
            }
            path_prompt::Outcome::Confirm(path) => path,
        };
        if path.is_empty() {
            self.status = "Enter a scenario file path".into();
            return Ok(());
        }
        let home = self.settings.locations.home.as_deref();
        let (entry, recording) =
            match scenarios::load(&crate::paths::resolve_user_path(&path, home)) {
                Ok(loaded) => loaded,
                Err(err) => {
                    self.status = format!("Import failed: {err}");
                    return Ok(());
                }
            };
        let mut setup = ResumeSetup::from_scenario(
            entry,
            recording,
            self.settings.human_seat,
            self.settings.timers(),
        );
        let kind = match source {
            Source::Player(dir) => {
                match scenarios::import(&dir, &setup.entry.path) {
                    Ok(copied) => setup.entry.path = copied,
                    Err(err) => {
                        self.status = format!("Import failed: {err}");
                        return Ok(());
                    }
                }
                if let Menu::Scenarios(list) = &mut self.menu {
                    list.reload(scenarios::list(&dir)?);
                }
                ResumeKind::Scenario
            }
            #[cfg(feature = "debug-menu")]
            Source::Debug => ResumeKind::Debug,
        };
        self.dialog = Some(Dialog::Resume(Box::new(Resume::new(kind, setup))));
        self.status.clear();
        Ok(())
    }

    pub(super) fn open_scenario_seat_picker(
        &mut self,
        entry: ScenarioEntry,
    ) -> Result<(), AppError> {
        let recording = rrmj_app::recordings::read(&entry.path)?;
        recording.validate().map_err(AppError::Engine)?;
        let setup = ResumeSetup::from_scenario(
            entry,
            recording,
            self.settings.human_seat,
            self.settings.timers(),
        );
        self.dialog = Some(Dialog::Resume(Box::new(Resume::new(
            ResumeKind::Scenario,
            setup,
        ))));
        Ok(())
    }

    pub(super) fn confirm_scenario_launch(&mut self, setup: ResumeSetup) -> Result<(), AppError> {
        let title = setup.entry.label.clone();
        self.session = Some(rrmj_app::Match::start_scenario(setup)?);
        self.table.reset();
        self.clear_overlays();
        self.screen = Screen::Table;
        self.status = format!("Scenario: {title}");
        self.settle_loaded_game()
    }
}
