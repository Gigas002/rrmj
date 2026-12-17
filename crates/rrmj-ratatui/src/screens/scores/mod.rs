//! The standings, over the table: the seats from first to last, the round, the honba and
//! the riichi sticks. The match holds while it is open; its key or Esc closes it.
//!
//! This module is its state and what keys do; [`view_model`] reads it, with what the
//! human's seat sees, into plain values, [`view`] draws them.
//!
//! ```text
//! ┌ Scores ──────────────────────────────────────┐
//! │ EAST round 2-2  honba 1  riichi sticks 0     │
//! │                                              │
//! │ 1. South (Right)  (dealer)   31000           │
//! │ 2. East (You)  (you)         25000           │
//! │ ...                                          │
//! │                                              │
//! │ s or Esc to close                            │
//! └──────────────────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_core::agent::PlayerView;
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
    /// Close the standings.
    Close,
    /// Quit (the standings close too).
    Quit,
}

/// The standings: they keep no state of their own, and read the table when drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Scores;

impl Scores {
    /// Handles `key`: the scores key or Esc closes; the quit key quits.
    pub fn key(&self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::Quit) {
            Outcome::Quit
        } else if keys.pressed(key, BindAction::Scores) || keys.pressed(key, BindAction::Back) {
            Outcome::Close
        } else {
            Outcome::Stay
        }
    }

    /// Draws the standings of what `view` sees: the view model, built now, through the
    /// view.
    pub fn draw(&self, view: &PlayerView, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(view, keys), theme, frame);
    }
}
