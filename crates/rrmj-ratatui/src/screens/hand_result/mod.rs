//! How the hand ended, over the table: who won what, or the draw, and the payments. The
//! match holds until Enter moves it on to the next hand.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Hand result ─────────────────────┐
//! │ Ron                              │
//! │ South wins from West: 3900       │
//! │ riichi, pinfu, dora 1            │
//! │                                  │
//! │ Press Enter to continue          │
//! └──────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_app::text::HandResultSummary;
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
    /// On to the next hand.
    Continue,
    /// Leave for the main menu.
    MainMenu,
    /// Quit.
    Quit,
}

/// The overlay's state: the hand's summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandResult {
    summary: HandResultSummary,
}

impl HandResult {
    /// The overlay for `summary`.
    pub fn new(summary: HandResultSummary) -> Self {
        Self { summary }
    }

    /// The hand's summary.
    pub fn summary(&self) -> &HandResultSummary {
        &self.summary
    }

    /// Handles `key`: Enter continues; the main-menu and quit keys leave.
    pub fn key(&self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::MainMenu) {
            Outcome::MainMenu
        } else if keys.activates(key) {
            Outcome::Continue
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
