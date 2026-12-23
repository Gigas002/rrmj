//! A list of recordings: the in-progress saves (Enter picks the seat and resumes) or the
//! finished matches (Enter replays). Esc goes back to the main menu.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Load game ─────────────────────────────────┐
//! │ > East 2 · 1 honba — saved 2026-12-17 14:02 │
//! │   South 1 — saved 2026-12-16 21:40          │
//! └─────────────────────────────────────────────┘
//!   Up/Down navigate  Enter select  Esc back  h help  ? rules
//! ```

use ratatui::Frame;
use rrmj_app::RecordingEntry;
use rrmj_core::replay::GameStatus;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::screens::main_menu::Item;
use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// Which recordings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Matches in progress, to resume.
    Saves,
    /// Finished matches, to replay.
    Replays,
}

impl Kind {
    /// The status of the recordings listed.
    pub fn status(self) -> GameStatus {
        match self {
            Self::Saves => GameStatus::InProgress,
            Self::Replays => GameStatus::Finished,
        }
    }

    /// The main menu's entry for this list: where Esc goes back to.
    pub fn item(self) -> Item {
        match self {
            Self::Saves => Item::Saves,
            Self::Replays => Item::Replays,
        }
    }
}

/// What a key did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Back to the main menu.
    Back,
    /// A recording was chosen.
    Open(RecordingEntry),
    /// The quit key.
    Quit,
}

/// The list's state: the recordings and the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recordings {
    kind: Kind,
    entries: Vec<RecordingEntry>,
    selected: usize,
}

impl Recordings {
    /// `entries` of `kind`, the cursor on the first.
    pub fn new(kind: Kind, entries: Vec<RecordingEntry>) -> Self {
        Self {
            kind,
            entries,
            selected: 0,
        }
    }

    /// Which recordings these are.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The recordings.
    pub fn entries(&self) -> &[RecordingEntry] {
        &self.entries
    }

    /// The cursor's index.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Handles `key`: the cursor moves, a recording is chosen, the list closes (Esc, or
    /// Enter when it is empty), or the player quits.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::Back) {
            return Outcome::Back;
        }
        if keys.activates(key) {
            return self
                .entries
                .get(self.selected)
                .map_or(Outcome::Back, |entry| Outcome::Open(entry.clone()));
        }
        if keys.pressed(key, BindAction::MenuUp) {
            self.selected = self.selected.saturating_sub(1);
        } else if keys.pressed(key, BindAction::MenuDown) {
            self.selected = (self.selected + 1).min(self.entries.len().saturating_sub(1));
        } else if keys.pressed(key, BindAction::Quit) {
            return Outcome::Quit;
        }
        Outcome::Stay
    }

    /// Draws the screen: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
