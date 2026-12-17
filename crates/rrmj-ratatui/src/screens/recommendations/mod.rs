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
use ratatui::crossterm::event::KeyCode;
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
    scroll: usize,
}

impl Recommendations {
    /// The list of `candidates`, scrolled to the top.
    pub fn new(candidates: Vec<Recommendation>) -> Self {
        Self {
            candidates,
            scroll: 0,
        }
    }

    /// The ways to win.
    pub fn candidates(&self) -> &[Recommendation] {
        &self.candidates
    }

    /// The first line shown.
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    fn scroll_by(&mut self, delta: isize) {
        // The closing hint follows these lines: it is the last one the scroll reaches.
        let last = view_model::lines(&self.candidates).len();
        self.scroll = self.scroll.saturating_add_signed(delta).min(last);
    }

    /// Handles `key`: the recommendations key or Esc closes, the quit key quits, the
    /// arrows scroll a line and the page keys a page.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::Quit) {
            return Outcome::Quit;
        }
        if keys.pressed(key, BindAction::Recommendations) || keys.pressed(key, BindAction::Back) {
            return Outcome::Close;
        }
        match key.code {
            KeyCode::Up => self.scroll_by(-1),
            KeyCode::Down => self.scroll_by(1),
            KeyCode::PageUp => self.scroll_by(-(PAGE as isize)),
            KeyCode::PageDown => self.scroll_by(PAGE as isize),
            _ => {}
        }
        Outcome::Stay
    }

    /// Draws the list: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
