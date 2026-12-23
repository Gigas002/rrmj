//! The keys, over any screen: every binding, section by section, those of the screen
//! underneath first. The scroll keys scroll it; its key or Esc closes it.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Help ─────────────────────────────────────────┐
//! │ At the table                                  │
//! │ Pass                         p                │
//! │ Ron                          r                │
//! │ ...                                           │
//! │                                               │
//! │ Up/Down scroll  PageUp/PageDown page  h/Esc … │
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
    /// A menu or a dialog.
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

/// Lines a page key scrolls.
const PAGE: usize = 12;

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Close the help.
    Close,
}

/// The help's state: the screen under it, the scroll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Help {
    context: Context,
    scroll: usize,
}

impl Help {
    /// The help over `context`.
    pub fn new(context: Context) -> Self {
        Self { context, scroll: 0 }
    }

    /// The screen under it.
    pub fn context(&self) -> Context {
        self.context
    }

    /// The first line shown.
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    /// Handles `key`: the help key, Esc or the quit key closes it; the scroll keys scroll a
    /// line or a page.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        let closes = [BindAction::Help, BindAction::Back, BindAction::Quit];
        if closes.iter().any(|action| keys.pressed(key, *action)) {
            return Outcome::Close;
        }
        self.scroll = self
            .scroll
            .saturating_add_signed(keys.scrolls(key, PAGE))
            .min(view_model::line_count() - 1);
        Outcome::Stay
    }

    /// Draws the help: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
