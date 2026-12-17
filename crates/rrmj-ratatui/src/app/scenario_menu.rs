use ratatui::crossterm::event::KeyEvent;

use super::path_input::{PathInputAction, PathInputDialog};
use super::{App, LoadGameSetup, LoadSetupField, Menu, ResumeSetupKind, Screen, TableMode};
use crate::error::AppError;
use crate::ui::input::BindAction;
use rrmj_app::scenarios::{self, ScenarioEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportScenarioTarget {
    Player,
    #[cfg(feature = "debug-menu")]
    Debug,
}

impl App {
    /// Handles the key when the scenario seat picker is open; `true` means
    /// the key was used and must not reach the screen underneath.
    pub(super) fn handle_scenario_setup_key_if_open(
        &mut self,
        key: KeyEvent,
    ) -> Result<bool, AppError> {
        if self.scenario_setup.is_some() && self.screen == Screen::MainMenu {
            self.handle_scenario_setup_key(key)?;
            return Ok(true);
        }
        Ok(false)
    }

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
                        let setup = LoadGameSetup::from_scenario(
                            entry,
                            recording,
                            self.settings.human_seat,
                            self.settings.timers(),
                        );
                        match self.import_scenario_target {
                            ImportScenarioTarget::Player => {
                                let dir = self.settings.resolved_scenarios_dir();
                                let mut setup = setup;
                                match scenarios::import(&dir, &setup.resume.entry.path) {
                                    Ok(copied) => {
                                        setup.resume.entry.path = copied;
                                        if let Menu::Scenarios(list) = &mut self.menu {
                                            list.reload(scenarios::list(&dir)?);
                                        }
                                    }
                                    Err(err) => {
                                        self.status = format!("Import failed: {err}");
                                        return Ok(());
                                    }
                                }
                                self.scenario_setup = Some(setup);
                            }
                            #[cfg(feature = "debug-menu")]
                            ImportScenarioTarget::Debug => {
                                let resume = setup.resume;
                                let entry = ScenarioEntry {
                                    path: resume.entry.path,
                                    id: resume.entry.recording_id,
                                    title: resume.entry.label,
                                    description: resume.entry.detail,
                                    tags: resume.recording.meta.tags.clone(),
                                };
                                self.debug_setup = Some(super::DebugScenarioSetup::new(
                                    entry,
                                    resume.recording,
                                    self.settings.human_seat,
                                ));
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
        self.scenario_setup = Some(LoadGameSetup::from_scenario(
            entry,
            recording,
            self.settings.human_seat,
            self.settings.timers(),
        ));
        Ok(())
    }

    fn handle_scenario_setup_key(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let action = self.keybinds().action_for(&key);
        if self.keybinds().is_bound(&key, BindAction::Back) {
            self.scenario_setup = None;
            return Ok(());
        }
        if self.is_activate(&key) {
            let confirm = self
                .scenario_setup
                .as_ref()
                .is_some_and(|setup| setup.selected == LoadSetupField::Confirm);
            if confirm {
                return self.confirm_scenario_launch();
            }
            if let Some(setup) = self.scenario_setup.as_mut() {
                setup.cycle_selected();
            }
            return Ok(());
        }
        let Some(setup) = self.scenario_setup.as_mut() else {
            return Ok(());
        };
        match action {
            Some(BindAction::MenuUp) => setup.select_prev(),
            Some(BindAction::MenuDown) => setup.select_next(),
            Some(BindAction::MenuToggle) | Some(BindAction::MenuCycle) => setup.cycle_selected(),
            Some(BindAction::Quit) => self.quit = true,
            _ => {}
        }
        Ok(())
    }

    fn confirm_scenario_launch(&mut self) -> Result<(), AppError> {
        let setup = self
            .scenario_setup
            .take()
            .expect("scenario setup present")
            .resume;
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

    pub fn resume_setup(&self) -> Option<(&LoadGameSetup, ResumeSetupKind)> {
        if let Some(load) = self.load_setup.as_ref() {
            return Some((load, ResumeSetupKind::SavedGame));
        }
        self.scenario_setup
            .as_ref()
            .map(|load| (load, ResumeSetupKind::Scenario))
    }

    pub fn import_scenario_open(&self) -> bool {
        self.import_scenario.is_some()
    }

    pub fn import_scenario_path(&self) -> Option<&str> {
        self.import_scenario.as_ref().map(PathInputDialog::path)
    }
}
