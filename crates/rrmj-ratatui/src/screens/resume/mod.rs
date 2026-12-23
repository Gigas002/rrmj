//! The seat picker before playing on from a recording, over the list it came from: a save,
//! a scenario, or (debug builds) one of the repository's scenarios. The human may take
//! another seat than the one it was saved with, and change the pacing (not for debug
//! scenarios, which run at the preferences' pace). Enter on the last entry starts; Esc
//! goes back.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Load game — choose seat ────────────┐
//! │ Save: East 2 · 1 honba              │
//! │                                     │
//! │ Originally played as: South         │
//! │ Resume in that seat unless you ...  │
//! │                                     │
//! │ Your seat: South (recommended)      │
//! │ CPU decision delay: 300 ms          │
//! │ Turn timer: 30 s                    │
//! │ Call response timer: 5 s            │
//! │ > Load game                         │
//! └─────────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_app::ResumeSetup;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// What is resumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// An in-progress save.
    Save,
    /// A scenario pack.
    Scenario,
    /// One of the repository's scenarios (debug builds).
    #[cfg(feature = "debug-menu")]
    Debug,
}

/// A field of the picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The human's seat.
    HumanSeat,
    /// How long a CPU waits before it acts.
    CpuStepDelay,
    /// The human's time for a turn.
    TurnTimer,
    /// The human's time to call a discard.
    ResponseTimer,
    /// Start.
    Confirm,
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Close the picker.
    Back,
    /// Start: take the setup with [`Resume::into_setup`].
    Start,
    /// The quit key.
    Quit,
}

/// The picker's state: what is resumed, its setup and the cursor.
#[derive(Debug, Clone)]
pub struct Resume {
    kind: Kind,
    setup: ResumeSetup,
    selected: Field,
}

impl Resume {
    /// A picker for `setup`, the cursor on the seat.
    pub fn new(kind: Kind, setup: ResumeSetup) -> Self {
        Self {
            kind,
            setup,
            selected: Field::HumanSeat,
        }
    }

    /// What is resumed.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The setup as it stands.
    pub fn setup(&self) -> &ResumeSetup {
        &self.setup
    }

    /// The setup to start with.
    pub fn into_setup(self) -> ResumeSetup {
        self.setup
    }

    /// The field under the cursor.
    pub fn selected(&self) -> Field {
        self.selected
    }

    /// The fields this picker has, in order: a debug scenario's pacing is not asked.
    pub fn fields(&self) -> &'static [Field] {
        match self.kind {
            #[cfg(feature = "debug-menu")]
            Kind::Debug => &[Field::HumanSeat, Field::Confirm],
            _ => &[
                Field::HumanSeat,
                Field::CpuStepDelay,
                Field::TurnTimer,
                Field::ResponseTimer,
                Field::Confirm,
            ],
        }
    }

    fn step(&mut self, forward: bool) {
        let fields = self.fields();
        let at = fields.iter().position(|f| *f == self.selected).unwrap_or(0);
        let by = if forward { 1 } else { fields.len() - 1 };
        self.selected = fields[(at + by) % fields.len()];
    }

    /// Changes the selected field: the next seat or preset.
    fn change(&mut self) {
        let setup = &mut self.setup;
        match self.selected {
            Field::HumanSeat => setup.cycle_seat(),
            Field::CpuStepDelay => setup.timers.cycle_cpu(),
            Field::TurnTimer => setup.timers.cycle_turn(),
            Field::ResponseTimer => setup.timers.cycle_response(),
            Field::Confirm => {}
        }
    }

    /// Handles `key`: the cursor moves (wrapping), a field changes (toggle, cycle, or
    /// Enter on it), play starts (Enter on the last entry), the picker closes, or the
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
            self.step(false);
        } else if keys.pressed(key, BindAction::MenuDown) {
            self.step(true);
        } else if keys.pressed(key, BindAction::MenuToggle)
            || keys.pressed(key, BindAction::MenuCycle)
        {
            self.change();
        } else if keys.pressed(key, BindAction::Quit) {
            return Outcome::Quit;
        }
        Outcome::Stay
    }

    /// Draws the picker: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
