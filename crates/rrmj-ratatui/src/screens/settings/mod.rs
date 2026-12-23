//! The preferences, over the main menu: the theme, the rules, the CPUs' default
//! difficulty, the human's seat and the pacing. Each change applies at once; Esc writes
//! them to `config.toml` (when there is one) and closes.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Settings ───────────────────────────────────┐
//! │ Settings — changes saved when you press Esc │
//! │                                             │
//! │ > Theme: Default (dark)                     │
//! │   Rules profile: standard                   │
//! │   ...                                       │
//! │                                             │
//! │ Config file: ~/.config/rrmj/config.toml     │
//! │ Keybinds: ~/.config/rrmj/keybinds.toml      │
//! └─────────────────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_core::ai::Difficulty;
use rrmj_core::rules::RulesProfileId;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// A preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The colours.
    Theme,
    /// The rules played.
    RulesProfile,
    /// A new CPU seat's difficulty.
    DefaultDifficulty,
    /// The human's seat in a new match.
    HumanSeat,
    /// How long a CPU waits before it acts.
    CpuStepDelay,
    /// The human's time for a turn.
    TurnTimer,
    /// The human's time to call a discard.
    ResponseTimer,
}

impl Field {
    /// Every field, in order.
    pub const ALL: [Self; 7] = [
        Self::Theme,
        Self::RulesProfile,
        Self::DefaultDifficulty,
        Self::HumanSeat,
        Self::CpuStepDelay,
        Self::TurnTimer,
        Self::ResponseTimer,
    ];
}

/// The preferences this screen changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefs {
    /// The theme's id.
    pub theme: String,
    /// The rules played.
    pub rules_profile: RulesProfileId,
    /// A new CPU seat's difficulty.
    pub default_difficulty: Difficulty,
    /// The human's seat in a new match.
    pub human_seat: usize,
    /// How long a CPU waits before it acts, in ms.
    pub cpu_step_delay_ms: u64,
    /// The human's time for a turn, in ms (0: none).
    pub turn_timer_ms: u64,
    /// The human's time to call a discard, in ms (0: none).
    pub response_timer_ms: u64,
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// A preference changed: apply [`SettingsScreen::prefs`].
    Changed,
    /// Save and close.
    Close,
    /// The quit key.
    Quit,
}

/// The screen's state: the preferences and the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsScreen {
    prefs: Prefs,
    selected: Field,
}

impl SettingsScreen {
    /// The screen showing `prefs`, the cursor on the theme.
    pub fn new(prefs: Prefs) -> Self {
        Self {
            prefs,
            selected: Field::Theme,
        }
    }

    /// The preferences as they stand.
    pub fn prefs(&self) -> &Prefs {
        &self.prefs
    }

    /// The field under the cursor.
    pub fn selected(&self) -> Field {
        self.selected
    }

    fn step(&mut self, by: usize) {
        let all = Field::ALL;
        let at = all.iter().position(|f| *f == self.selected).unwrap_or(0);
        self.selected = all[(at + by) % all.len()];
    }

    /// Changes the selected preference to its next value.
    fn change(&mut self) {
        let prefs = &mut self.prefs;
        match self.selected {
            Field::Theme => {
                let ids = Theme::IDS;
                let at = ids.iter().position(|id| *id == prefs.theme).unwrap_or(0);
                prefs.theme = ids[(at + 1) % ids.len()].to_string();
            }
            Field::RulesProfile => prefs.rules_profile = prefs.rules_profile.next(),
            Field::DefaultDifficulty => {
                prefs.default_difficulty =
                    rrmj_app::prefs::cycle_difficulty(prefs.default_difficulty);
            }
            Field::HumanSeat => prefs.human_seat = (prefs.human_seat + 1) % 4,
            Field::CpuStepDelay => {
                prefs.cpu_step_delay_ms = rrmj_app::prefs::cycle_cpu(prefs.cpu_step_delay_ms);
            }
            Field::TurnTimer => {
                prefs.turn_timer_ms = rrmj_app::prefs::cycle_turn(prefs.turn_timer_ms);
            }
            Field::ResponseTimer => {
                prefs.response_timer_ms = rrmj_app::prefs::cycle_response(prefs.response_timer_ms);
            }
        }
    }

    /// Handles `key`: the cursor moves (wrapping), a preference changes (toggle, cycle
    /// or Enter), the screen closes (Esc), or the player quits.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::Back) {
            return Outcome::Close;
        }
        if keys.activates(key)
            || keys.pressed(key, BindAction::MenuToggle)
            || keys.pressed(key, BindAction::MenuCycle)
        {
            self.change();
            return Outcome::Changed;
        }
        if keys.pressed(key, BindAction::MenuUp) {
            self.step(Field::ALL.len() - 1);
        } else if keys.pressed(key, BindAction::MenuDown) {
            self.step(1);
        } else if keys.pressed(key, BindAction::Quit) {
            return Outcome::Quit;
        }
        Outcome::Stay
    }

    /// Draws the screen: its view model, built now from it and where the preferences are
    /// written (`config`, none for `--no-config`) and the keys read (`keybinds`), through
    /// its view.
    pub fn draw(
        &self,
        files: view_model::Files<'_>,
        keys: &Keybinds,
        theme: &Theme,
        frame: &mut Frame,
    ) {
        view::draw(&view_model::build(self, files, keys), theme, frame);
    }
}
