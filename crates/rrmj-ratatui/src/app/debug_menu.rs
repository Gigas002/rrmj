#![cfg(feature = "debug-menu")]

use ratatui::crossterm::event::KeyEvent;

use super::{App, DebugScenarioSetup, DebugSetupField, Screen, TableMode};
use crate::error::AppError;
use crate::ui::input::BindAction;
use rrmj_app::scenarios::ScenarioEntry;

impl App {
    /// Handles the key when the debug seat picker is open; `true` means the
    /// key was used and must not reach the screen underneath.
    pub(super) fn handle_debug_setup_key_if_open(
        &mut self,
        key: KeyEvent,
    ) -> Result<bool, AppError> {
        if self.debug_setup.is_some() && self.screen == Screen::MainMenu {
            self.handle_debug_setup_key(key)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn open_debug_seat_picker(&mut self, entry: ScenarioEntry) -> Result<(), AppError> {
        let recording = rrmj_app::recordings::read(&entry.path)?;
        recording.validate().map_err(AppError::Engine)?;
        self.debug_setup = Some(DebugScenarioSetup::new(
            entry,
            recording,
            self.settings.human_seat,
        ));
        Ok(())
    }

    fn handle_debug_setup_key(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let action = self.keybinds().action_for(&key);
        if self.keybinds().is_bound(&key, BindAction::Back) {
            self.debug_setup = None;
            return Ok(());
        }
        if self.is_activate(&key) {
            let confirm = self
                .debug_setup
                .as_ref()
                .is_some_and(|setup| setup.selected == DebugSetupField::Confirm);
            if confirm {
                return self.confirm_debug_scenario();
            }
            if let Some(setup) = self.debug_setup.as_mut()
                && setup.selected == DebugSetupField::HumanSeat
            {
                setup.cycle_seat();
            }
            return Ok(());
        }
        let Some(setup) = self.debug_setup.as_mut() else {
            return Ok(());
        };
        match action {
            Some(BindAction::MenuUp) => setup.select_prev(),
            Some(BindAction::MenuDown) => setup.select_next(),
            Some(BindAction::MenuToggle) | Some(BindAction::MenuCycle) => {
                if setup.selected == DebugSetupField::HumanSeat {
                    setup.cycle_seat();
                }
            }
            Some(BindAction::Quit) => self.quit = true,
            _ => {}
        }
        Ok(())
    }

    fn confirm_debug_scenario(&mut self) -> Result<(), AppError> {
        let setup = self.debug_setup.take().expect("debug setup present");
        let human = setup.selected_seat;
        let title = setup.entry.title.clone();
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

    pub fn debug_setup(&self) -> Option<&DebugScenarioSetup> {
        self.debug_setup.as_ref()
    }

    pub fn debug_setup_open(&self) -> bool {
        self.debug_setup.is_some()
    }
}
