//! The match's final scores, over the table. Enter or Esc goes back to the main menu.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Match over ────────────────────┐
//! │ East: 31000                    │
//! │ South: 24000                   │
//! │ West: 25000                    │
//! │ North: 20000                   │
//! │                                │
//! │ Press Enter to return to menu  │
//! └────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_app::text::SeatNames;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Back to the main menu (Enter or Esc).
    Close,
    /// The main-menu key.
    MainMenu,
    /// Quit.
    Quit,
}

/// The overlay's state: the final scores, by seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchOver {
    scores: [i32; 4],
    names: SeatNames,
}

impl MatchOver {
    /// The overlay for the final `scores` of the seats, named as in the last hand.
    pub fn new(scores: [i32; 4], names: SeatNames) -> Self {
        Self { scores, names }
    }

    /// The final scores, by seat.
    pub fn scores(&self) -> [i32; 4] {
        self.scores
    }

    /// The seats' names.
    pub fn names(&self) -> SeatNames {
        self.names
    }

    /// Handles `key`: Enter or Esc closes; the main-menu and quit keys leave.
    pub fn key(&self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::MainMenu) {
            Outcome::MainMenu
        } else if keys.activates(key) || keys.pressed(key, BindAction::Back) {
            Outcome::Close
        } else if keys.pressed(key, BindAction::Quit) {
            Outcome::Quit
        } else {
            Outcome::Stay
        }
    }

    /// Draws the overlay: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
