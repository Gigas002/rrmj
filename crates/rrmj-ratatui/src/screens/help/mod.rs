//! The keys, over any screen: every binding, then what the screen underneath adds (the
//! table's pause and leave keys, the scenario list's filter and import, the replay's
//! playback keys). Its key or Esc closes it.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Help ─────────────────────────────────────────┐
//! │ Keybind help — press h or Esc to close        │
//! │                                               │
//! │ Menu up                      Up               │
//! │ ...                                           │
//! │ At the table                                  │
//! │ Back                         Esc              │
//! │   Pause menu: resume, save game, ...          │
//! └───────────────────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// The screen under the help, whose own keys it adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    /// A menu or a dialog: the bindings say it all.
    Menu,
    /// The player's scenario list.
    Scenarios,
    /// The debug scenario list.
    #[cfg(feature = "debug-menu")]
    DebugScenarios,
    /// The match in play.
    Table,
    /// A replay.
    Replay,
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Close the help.
    Close,
}

/// The help's state: the screen under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Help {
    context: Context,
}

impl Help {
    /// The help over `context`.
    pub fn new(context: Context) -> Self {
        Self { context }
    }

    /// The screen under it.
    pub fn context(&self) -> Context {
        self.context
    }

    /// Handles `key`: the help key, Esc or the quit key closes it.
    pub fn key(&self, key: Key, keys: &Keybinds) -> Outcome {
        let closes = [BindAction::Help, BindAction::Back, BindAction::Quit];
        if closes.iter().any(|action| keys.pressed(key, *action)) {
            Outcome::Close
        } else {
            Outcome::Stay
        }
    }

    /// Draws the help: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
