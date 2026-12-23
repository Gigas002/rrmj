//! Ways the human's hand could win, over the table: each with its shanten, how it would
//! win, its shape and its value. The match holds while it is open; the arrows and page
//! keys scroll; its key or Esc closes it.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Recommendations ───────────────────────────────┐
//! │ Win path recommendations                       │
//! │ Sorted by expected points, then shanten.       │
//! │                                                │
//! │ 1. 1-shanten — ron or tsumo                    │
//! │    123m 456p 789s 55z + 34m                    │
//! │    riichi, pinfu · 2000                        │
//! │                                                │
//! │ e / Esc to close  Up/Down scroll               │
//! └────────────────────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_app::text::SeatNames;
use rrmj_core::rules::Recommendation;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// Lines a page key scrolls.
const PAGE: usize = 8;

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Close the list.
    Close,
    /// Quit (the list closes too).
    Quit,
}

/// The list's state: the ways to win, worked out when it opened, and the scroll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recommendations {
    candidates: Vec<Recommendation>,
    names: SeatNames,
    scroll: usize,
}

impl Recommendations {
    /// The list of `candidates`, the seats called `names`, scrolled to the top.
    pub fn new(candidates: Vec<Recommendation>, names: SeatNames) -> Self {
        Self {
            candidates,
            names,
            scroll: 0,
        }
    }

    /// The ways to win.
    pub fn candidates(&self) -> &[Recommendation] {
        &self.candidates
    }

    /// The seats' names.
    pub fn names(&self) -> SeatNames {
        self.names
    }

    /// The first line shown.
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    fn scroll_by(&mut self, delta: isize) {
        let last = view_model::lines(&self.candidates, self.names).len() - 1;
        self.scroll = self.scroll.saturating_add_signed(delta).min(last);
    }

    /// Handles `key`: the recommendations key or Esc closes, the quit key quits, the
    /// scroll keys scroll a line or a page.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::Quit) {
            return Outcome::Quit;
        }
        if keys.pressed(key, BindAction::Recommendations) || keys.pressed(key, BindAction::Back) {
            return Outcome::Close;
        }
        self.scroll_by(keys.scrolls(key, PAGE));
        Outcome::Stay
    }

    /// Draws the list: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
