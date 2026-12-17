//! The new-game form, over the main menu: who plays each seat and how well, the human's
//! seat, and the pacing. Enter on "Start match" starts it; Esc goes back.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ New game setup ─────────────────────┐
//! │ Configure seats, then confirm.      │
//! │                                     │
//! │ East: [Human]  (Medium)             │
//! │ South: [CPU]  (Hard)                │
//! │ ...                                 │
//! │ Your seat: East                     │
//! │ CPU decision delay: 300 ms          │
//! │ Turn timer: 30 s                    │
//! │ Call response timer: 5 s            │
//! │ > Start match                       │
//! │                                     │
//! │ Up/Down navigate  Space/Tab change  │
//! └─────────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_app::{MatchSetup, Timers};
use rrmj_core::ai::Difficulty;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// A field of the form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Who plays a seat.
    SeatType(usize),
    /// How well a CPU seat plays.
    SeatDifficulty(usize),
    /// The human's seat.
    HumanSeat,
    /// How long a CPU waits before it acts.
    CpuStepDelay,
    /// The human's time for a turn.
    TurnTimer,
    /// The human's time to call a discard.
    ResponseTimer,
    /// Start the match.
    Confirm,
}

impl Field {
    /// Every field, in the order the cursor moves through them.
    pub const ALL: [Self; 13] = [
        Self::SeatType(0),
        Self::SeatType(1),
        Self::SeatType(2),
        Self::SeatType(3),
        Self::SeatDifficulty(0),
        Self::SeatDifficulty(1),
        Self::SeatDifficulty(2),
        Self::SeatDifficulty(3),
        Self::HumanSeat,
        Self::CpuStepDelay,
        Self::TurnTimer,
        Self::ResponseTimer,
        Self::Confirm,
    ];
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Close the form.
    Back,
    /// Start the match: take the setup with [`NewGame::into_setup`].
    Start,
    /// The quit key.
    Quit,
}

/// The form's state: the setup and the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewGame {
    setup: MatchSetup,
    selected: Field,
}

impl NewGame {
    /// A form starting from the preferences: CPUs at `difficulty`, the human in
    /// `human_seat`, paced by `timers`.
    pub fn new(difficulty: Difficulty, human_seat: usize, timers: Timers) -> Self {
        Self {
            setup: MatchSetup::new(difficulty, human_seat, timers),
            selected: Field::SeatType(0),
        }
    }

    /// The setup as it stands.
    pub fn setup(&self) -> &MatchSetup {
        &self.setup
    }

    /// The setup to start the match with.
    pub fn into_setup(self) -> MatchSetup {
        self.setup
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

    /// Changes the selected field: the next player, difficulty, seat or preset.
    fn change(&mut self) {
        let setup = &mut self.setup;
        match self.selected {
            Field::SeatType(seat) => setup.toggle_slot(seat),
            Field::SeatDifficulty(seat) => setup.cycle_difficulty(seat),
            Field::HumanSeat => setup.next_human_seat(),
            Field::CpuStepDelay => setup.timers.cycle_cpu(),
            Field::TurnTimer => setup.timers.cycle_turn(),
            Field::ResponseTimer => setup.timers.cycle_response(),
            Field::Confirm => {}
        }
    }

    /// Handles `key`: the cursor moves (wrapping), a field changes (toggle, cycle, or
    /// Enter on it), the match starts (Enter on "Start match"), the form closes, or the
    /// player quits.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::Back) {
            return Outcome::Back;
        }
        if keys.activates(key) {
            if self.selected == Field::Confirm {
                return Outcome::Start;
            }
            self.change();
        } else if keys.pressed(key, BindAction::MenuUp) {
            self.step(Field::ALL.len() - 1);
        } else if keys.pressed(key, BindAction::MenuDown) {
            self.step(1);
        } else if keys.pressed(key, BindAction::MenuToggle)
            || keys.pressed(key, BindAction::MenuCycle)
        {
            self.change();
        } else if keys.pressed(key, BindAction::Quit) {
            return Outcome::Quit;
        }
        Outcome::Stay
    }

    /// Draws the form: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
