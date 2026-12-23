//! The menus: the main menu, the lists of recordings and scenarios, and the dialogs
//! over them (new game, seat picker, settings, import); what their outcomes do.

use ratatui::crossterm::event::KeyEvent;
use rrmj_i18n::t;

use crate::error::AppError;
use crate::ui::input::{BindAction, Key, format_chord};
use rrmj_app::recordings::{self, RecordingEntry};
use rrmj_app::scenarios;

use crate::screens::main_menu::{self, Item as MainMenuItem, MainMenu};
use crate::screens::new_game::{self, NewGame};
use crate::screens::recordings::{self as recordings_screen, Kind as RecordingsKind, Recordings};
use crate::screens::resume::{self, Kind as ResumeKind, Resume};
use crate::screens::scenarios::{self as scenarios_screen, Scenarios, Source};
use crate::screens::settings::view_model::Files as SettingsFiles;
use crate::screens::settings::{self as settings_screen, Prefs, SettingsScreen};
use rrmj_app::ResumeSetup;
use rrmj_core::game::GamePhase;
use rrmj_core::replay::GameStatus;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::{App, Dialog, Leave, Menu};

#[cfg(test)]
mod tests;

impl App {
    /// Hands `key` to the menu screen and acts on what it asks for.
    pub(super) fn handle_menu(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let key = Key::new(key.code, key.modifiers);
        let keys = &self.settings.keybinds;
        match &mut self.menu {
            Menu::Main(menu) => match menu.key(key, keys) {
                main_menu::Outcome::Stay => Ok(()),
                main_menu::Outcome::Chosen(item) => self.choose(item),
                main_menu::Outcome::Quit => {
                    self.leave_match(Leave::Quit);
                    Ok(())
                }
            },
            Menu::Recordings(list) => {
                let kind = list.kind();
                match list.key(key, keys) {
                    recordings_screen::Outcome::Stay => Ok(()),
                    recordings_screen::Outcome::Back => {
                        self.menu = Menu::Main(MainMenu::at(kind.item()));
                        Ok(())
                    }
                    recordings_screen::Outcome::Open(entry) => match kind {
                        RecordingsKind::Saves => self.open_load_seat_picker(entry),
                        RecordingsKind::Replays => self.open_replay(entry),
                    },
                    recordings_screen::Outcome::Quit => {
                        self.leave_match(Leave::Quit);
                        Ok(())
                    }
                }
            }
            Menu::Scenarios(list) => {
                let source = list.source().clone();
                match list.key(key, keys) {
                    scenarios_screen::Outcome::Stay => Ok(()),
                    scenarios_screen::Outcome::Back => {
                        self.menu = Menu::Main(MainMenu::at(source.item()));
                        Ok(())
                    }
                    scenarios_screen::Outcome::Import => {
                        self.open_import_scenario(source);
                        Ok(())
                    }
                    scenarios_screen::Outcome::Open(entry) => match source {
                        Source::Player(_) => self.open_scenario_seat_picker(entry),
                        #[cfg(feature = "debug-menu")]
                        Source::Debug => self.open_debug_seat_picker(entry),
                    },
                    scenarios_screen::Outcome::Quit => {
                        self.leave_match(Leave::Quit);
                        Ok(())
                    }
                }
            }
        }
    }
    /// Acts on the main menu's `item`.
    pub(super) fn choose(&mut self, item: MainMenuItem) -> Result<(), AppError> {
        match item {
            MainMenuItem::NewGame => {
                self.dialog = Some(Dialog::NewGame(NewGame::new(
                    self.settings.default_difficulty,
                    self.settings.human_seat,
                    self.settings.timers(),
                )));
            }
            MainMenuItem::Saves => self.open_recordings(RecordingsKind::Saves)?,
            MainMenuItem::Replays => self.open_recordings(RecordingsKind::Replays)?,
            MainMenuItem::Scenarios => {
                let dir = self.settings.resolved_scenarios_dir();
                self.open_scenarios(Source::Player(dir))?;
            }
            #[cfg(feature = "debug-menu")]
            MainMenuItem::Debug => self.open_scenarios(Source::Debug)?,
            MainMenuItem::Settings => {
                self.dialog = Some(Dialog::Settings(SettingsScreen::new(self.prefs())));
            }
            MainMenuItem::Exit => self.leave_match(Leave::Quit),
        }
        Ok(())
    }
    /// Lists the saves or the replays.
    pub(super) fn open_recordings(&mut self, kind: RecordingsKind) -> Result<(), AppError> {
        let entries = self.library().list(kind.status())?;
        self.status = if entries.is_empty() {
            match kind {
                RecordingsKind::Saves => t!("status-no-saves").into(),
                RecordingsKind::Replays => t!("status-no-replays").into(),
            }
        } else {
            String::new()
        };
        self.menu = Menu::Recordings(Recordings::new(kind, entries));
        Ok(())
    }
    /// Lists the scenarios of `source`.
    pub(super) fn open_scenarios(&mut self, source: Source) -> Result<(), AppError> {
        let dir = match &source {
            Source::Player(dir) => dir.clone(),
            #[cfg(feature = "debug-menu")]
            Source::Debug => crate::paths::bundled_debug_scenarios_dir(),
        };
        let entries = scenarios::list(&dir)?;
        self.status = if !entries.is_empty() {
            String::new()
        } else if matches!(source, Source::Player(_)) {
            {
                let key = format_chord(self.settings.keybinds.chord(BindAction::ImportScenario));
                t!(
                    "status-no-scenarios-import",
                    path = dir.display().to_string(),
                    key = key
                )
            }
        } else {
            t!("status-no-scenarios", path = dir.display().to_string())
        };
        self.menu = Menu::Scenarios(Scenarios::new(source, entries));
        Ok(())
    }
    /// Draws the menu screen.
    pub fn draw_menu(&self, frame: &mut ratatui::Frame, theme: &Theme) {
        let keys = &self.settings.keybinds;
        match &self.menu {
            Menu::Main(menu) => menu.draw(keys, theme, frame),
            Menu::Recordings(list) => list.draw(keys, theme, frame),
            Menu::Scenarios(list) => list.draw(keys, theme, frame),
        }
    }
    pub(super) fn open_load_seat_picker(&mut self, entry: RecordingEntry) -> Result<(), AppError> {
        let recording = recordings::read(&entry.path)?;
        if recording.game_status != GameStatus::InProgress {
            self.status = t!("status-only-in-progress").into();
            return Ok(());
        }
        if recording.game_phase == GamePhase::Ended {
            self.status = t!("status-save-finished").into();
            return Ok(());
        }
        let setup = ResumeSetup::new(
            entry,
            recording,
            self.settings.human_seat,
            self.settings.timers(),
        );
        self.dialog = Some(Dialog::Resume(Box::new(Resume::new(
            ResumeKind::Save,
            setup,
        ))));
        Ok(())
    }
    /// Hands `key` to the open form and acts on what it asks for.
    pub(super) fn handle_dialog(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let key = Key::new(key.code, key.modifiers);
        let keys = &self.settings.keybinds;
        match &mut self.dialog {
            None => Ok(()),
            Some(Dialog::NewGame(form)) => match form.key(key, keys) {
                new_game::Outcome::Stay => Ok(()),
                new_game::Outcome::Back => {
                    self.dialog = None;
                    Ok(())
                }
                new_game::Outcome::Start => match self.dialog.take() {
                    Some(Dialog::NewGame(form)) => self.start_match(form.into_setup()),
                    _ => Ok(()),
                },
                new_game::Outcome::Quit => {
                    self.leave_match(Leave::Quit);
                    Ok(())
                }
            },
            Some(Dialog::Resume(picker)) => match picker.key(key, keys) {
                resume::Outcome::Stay => Ok(()),
                resume::Outcome::Back => {
                    self.dialog = None;
                    Ok(())
                }
                resume::Outcome::Start => match self.dialog.take() {
                    Some(Dialog::Resume(picker)) => {
                        let kind = picker.kind();
                        let setup = (*picker).into_setup();
                        match kind {
                            ResumeKind::Save => self.confirm_load_game(setup),
                            ResumeKind::Scenario => self.confirm_scenario_launch(setup),
                            #[cfg(feature = "debug-menu")]
                            ResumeKind::Debug => self.confirm_debug_scenario(setup),
                        }
                    }
                    _ => Ok(()),
                },
                resume::Outcome::Quit => {
                    self.leave_match(Leave::Quit);
                    Ok(())
                }
            },
            Some(Dialog::Import { prompt, source }) => {
                let source = source.clone();
                let outcome = prompt.key(key, keys);
                self.import_scenario(outcome, source)
            }
            Some(Dialog::Settings(screen)) => match screen.key(key, keys) {
                settings_screen::Outcome::Stay => Ok(()),
                settings_screen::Outcome::Changed => {
                    let prefs = screen.prefs().clone();
                    self.apply_prefs(prefs);
                    Ok(())
                }
                settings_screen::Outcome::Close => {
                    self.settings.save_config()?;
                    self.dialog = None;
                    Ok(())
                }
                settings_screen::Outcome::Quit => {
                    self.leave_match(Leave::Quit);
                    Ok(())
                }
            },
        }
    }
    /// The preferences the Settings screen changes, as they stand.
    pub(super) fn prefs(&self) -> Prefs {
        let s = &self.settings;
        Prefs {
            theme: s.theme.clone(),
            rules_profile: s.rules_profile,
            default_difficulty: s.default_difficulty,
            human_seat: s.human_seat,
            cpu_step_delay_ms: s.cpu_step_delay_ms,
            turn_timer_ms: s.turn_timer_ms,
            response_timer_ms: s.response_timer_ms,
        }
    }
    /// Takes on `prefs` from the Settings screen: they apply at once (the theme too).
    pub(super) fn apply_prefs(&mut self, prefs: Prefs) {
        let s = &mut self.settings;
        s.theme = prefs.theme;
        s.rules_profile = prefs.rules_profile;
        s.default_difficulty = prefs.default_difficulty;
        s.human_seat = prefs.human_seat;
        s.cpu_step_delay_ms = prefs.cpu_step_delay_ms;
        s.turn_timer_ms = prefs.turn_timer_ms;
        s.response_timer_ms = prefs.response_timer_ms;
    }
    /// Draws the open form, if any.
    pub fn draw_dialog(&self, frame: &mut ratatui::Frame, theme: &Theme) {
        let keys = &self.settings.keybinds;
        match &self.dialog {
            None => {}
            Some(Dialog::NewGame(form)) => form.draw(keys, theme, frame),
            Some(Dialog::Resume(picker)) => picker.draw(keys, theme, frame),
            Some(Dialog::Import { prompt, .. }) => prompt.draw(keys, theme, frame),
            Some(Dialog::Settings(screen)) => {
                let files = SettingsFiles {
                    config: self.settings.config_path.as_deref(),
                    keybinds: &self.settings.keybinds_path,
                };
                screen.draw(files, keys, theme, frame);
            }
        }
    }
}
