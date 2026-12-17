//! A file path typed in a dialog: where to save the match (over the pause menu), or a
//! scenario to import (over the scenario list). It starts with a suggested path; Enter
//! takes the path, Esc cancels.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Save game ─────────────────────────────────────┐
//! │ Save in-progress game (game_status = in_progress). │
//! │                                                │
//! │ ~/.local/share/rrmj/recordings/save.rrmj.json█ │
//! │                                                │
//! │ Enter save  Esc cancel                         │
//! └────────────────────────────────────────────────┘
//! ```

use std::path::Path;

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// What the path is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// Where to save the match in play.
    Save,
    /// A scenario file to import.
    Import,
}

/// What a key did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Close without a path.
    Cancel,
    /// The path typed, trimmed (empty if nothing was).
    Confirm(String),
}

/// The prompt's state: what it is for and the text typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathPrompt {
    purpose: Purpose,
    path: String,
}

impl PathPrompt {
    /// A prompt for `purpose` starting from `suggested`.
    pub fn new(purpose: Purpose, suggested: &Path) -> Self {
        Self {
            purpose,
            path: suggested.display().to_string(),
        }
    }

    /// What the path is for.
    pub fn purpose(&self) -> Purpose {
        self.purpose
    }

    /// The text typed.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Handles `key`: a character is typed (with or without Shift), Backspace erases the
    /// last, Enter takes the path, Esc cancels.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::Back) {
            return Outcome::Cancel;
        }
        if keys.activates(key) {
            return Outcome::Confirm(self.path.trim().to_string());
        }
        match key.code {
            KeyCode::Backspace => {
                self.path.pop();
            }
            KeyCode::Char(c) if (key.modifiers - KeyModifiers::SHIFT).is_empty() => {
                self.path.push(c);
            }
            _ => {}
        }
        Outcome::Stay
    }

    /// Draws the prompt: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
