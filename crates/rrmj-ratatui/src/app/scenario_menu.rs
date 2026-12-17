use ratatui::crossterm::event::KeyEvent;

use super::path_input::{PathInputAction, PathInputDialog};
use super::{App, Dialog, Menu, Screen, TableMode};
use crate::error::AppError;
use crate::screens::resume::{Kind as ResumeKind, Resume};
use crate::ui::input::BindAction;
use rrmj_app::ResumeSetup;
use rrmj_app::scenarios::{self, ScenarioEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportScenarioTarget {
    Player,
    #[cfg(feature = "debug-menu")]
    Debug,
}

impl App {
    fn default_import_scenario_path(&self, target: ImportScenarioTarget) -> std::path::PathBuf {
        let dir = match target {
            ImportScenarioTarget::Player => self.settings.resolved_scenarios_dir(),
            #[cfg(feature = "debug-menu")]
            ImportScenarioTarget::Debug => crate::paths::bundled_debug_scenarios_dir(),
        };
        dir.join("import.rrmj.json")
    }

    pub(super) fn open_import_scenario(&mut self, target: ImportScenarioTarget) {
        self.import_scenario_target = target;
        let path = self.default_import_scenario_path(target);
        self.import_scenario = Some(PathInputDialog::new(path));
    }

    fn close_import_scenario(&mut self) {
        self.import_scenario = None;
    }

    pub(super) fn handle_import_scenario_key(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let is_activate = self.is_activate(&key);
        let is_back = self.keybinds().is_bound(&key, BindAction::Back);
        let dialog = self.import_scenario.as_mut().expect("import dialog open");
        match dialog.handle_key(key, is_activate, is_back) {
            PathInputAction::Continue => {}
            PathInputAction::Cancel => self.close_import_scenario(),
            PathInputAction::Confirm(path) => {
                if path.is_empty() {
                    self.status = "Enter a scenario file path".into();
                    return Ok(());
                }
                match scenarios::load(&crate::paths::resolve_user_path(
                    path.trim(),
                    self.settings.locations.home.as_deref(),
                )) {
                    Ok((entry, recording)) => {
                        let mut setup = ResumeSetup::from_scenario(
                            entry,
                            recording,
                            self.settings.human_seat,
                            self.settings.timers(),
                        );
                        match self.import_scenario_target {
                            ImportScenarioTarget::Player => {
                                let dir = self.settings.resolved_scenarios_dir();
                                match scenarios::import(&dir, &setup.entry.path) {
                                    Ok(copied) => {
                                        setup.entry.path = copied;
                                        if let Menu::Scenarios(list) = &mut self.menu {
                                            list.reload(scenarios::list(&dir)?);
                                        }
                                    }
                                    Err(err) => {
                                        self.status = format!("Import failed: {err}");
                                        return Ok(());
                                    }
                                }
                                self.dialog = Some(Dialog::Resume(Box::new(Resume::new(
                                    ResumeKind::Scenario,
                                    setup,
                                ))));
                            }
                            #[cfg(feature = "debug-menu")]
                            ImportScenarioTarget::Debug => {
                                self.dialog = Some(Dialog::Resume(Box::new(Resume::new(
                                    ResumeKind::Debug,
                                    setup,
                                ))));
                            }
                        }
                        self.close_import_scenario();
                        self.status.clear();
                    }
                    Err(err) => self.status = format!("Import failed: {err}"),
                }
            }
        }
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
        self.table_mode = TableMode::Normal;
        self.tile_index = 0;
        self.hand_result = None;
        self.game_summary = None;
        self.screen = Screen::Table;
        self.status = format!("Scenario: {title}");
        self.settle_loaded_game()
    }

    pub fn import_scenario_open(&self) -> bool {
        self.import_scenario.is_some()
    }

    pub fn import_scenario_path(&self) -> Option<&str> {
        self.import_scenario.as_ref().map(PathInputDialog::path)
    }
}
