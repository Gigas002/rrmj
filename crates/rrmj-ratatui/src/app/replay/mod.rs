//! A replay: opening it from its list, bringing it to the clock, what its keys ask for.

use ratatui::crossterm::event::KeyEvent;
use rrmj_i18n::t;

use crate::error::AppError;
use crate::ui::input::Key;
use rrmj_app::recordings::{self, RecordingEntry};

use crate::screens::replay::{self, Replay};

use super::{App, Leave, Screen};

#[cfg(test)]
mod tests;

impl App {
    pub(super) fn open_replay(&mut self, entry: RecordingEntry) -> Result<(), AppError> {
        let recording = recordings::read(&entry.path)?;
        let step_delay_ms = rrmj_app::prefs::normalize_cpu(
            recording
                .cpu_step_delay_ms
                .unwrap_or(self.settings.cpu_step_delay_ms),
        );
        let replay = Replay::new(entry, rrmj_app::Playback::new(recording, step_delay_ms)?);
        self.status = t!("status-replay", title = replay.title());
        self.replay = Some(replay);
        self.screen = Screen::Replay;
        Ok(())
    }
    pub(super) fn tick_replay(&mut self) -> Result<(), AppError> {
        if self.screen != Screen::Replay {
            return Ok(());
        }
        if let Some(replay) = self.replay.as_mut() {
            replay.update(self.now)?;
            self.status = replay.status();
        }
        Ok(())
    }
    /// Hands `key` to the replay and acts on what it asks for.
    pub(super) fn handle_replay(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let Some(replay) = self.replay.as_mut() else {
            return Ok(());
        };
        let key = Key::new(key.code, key.modifiers);
        match replay.key(key, &self.settings.keybinds, self.now)? {
            replay::Outcome::Stay => self.status = replay.status(),
            replay::Outcome::Back => {
                self.replay = None;
                self.screen = Screen::MainMenu;
            }
            replay::Outcome::Quit => self.leave_match(Leave::Quit),
        }
        Ok(())
    }
}
