//! The riichi cheatsheet, over any screen: yaku with examples, scoring, the point tables,
//! the tiles. The arrows and page keys scroll; its key, `y` or Esc closes it.
//!
//! This module is its state and what keys do; [`content`] is the cheatsheet,
//! [`view_model`] reads both into plain values, [`view`] draws them.
//!
//! ```text
//! ┌ Riichi Mahjong Cheatsheet ───────────────────────────────┐
//! │ RIICHI MAHJONG CHEATSHEET                                │
//! │                                                          │
//! │ CLOSED HAND REQUIRED                                     │
//! │ Riichi (1 han) — declare with a closed tenpai hand       │
//! │     ex: 123m 456p 789s 11z + 34m                         │
//! │ ...                                                      │
//! └──────────────────────────────────────────────────────────┘
//! ```

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

pub mod content;
#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// Lines a page key scrolls.
const PAGE: usize = 12;

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Close the cheatsheet.
    Close,
}

/// The cheatsheet's state: the scroll.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rules {
    scroll: usize,
}

/// Whether `key` is `y`, the cheatsheet's second key.
pub fn is_y(key: Key) -> bool {
    key.code == KeyCode::Char('y') && key.modifiers == KeyModifiers::NONE
}

impl Rules {
    /// The first line shown.
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    fn scroll_to(&mut self, line: usize) {
        self.scroll = line.min(content::line_count().saturating_sub(1));
    }

    /// Handles `key`: its key, `y`, Esc or the quit key closes it; the arrows scroll a line
    /// and the page keys a page.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        let closes = [
            BindAction::RulesReference,
            BindAction::Back,
            BindAction::Quit,
        ];
        if is_y(key) || closes.iter().any(|action| keys.pressed(key, *action)) {
            return Outcome::Close;
        }
        match key.code {
            KeyCode::Up => self.scroll_to(self.scroll.saturating_sub(1)),
            KeyCode::Down => self.scroll_to(self.scroll + 1),
            KeyCode::PageUp => self.scroll_to(self.scroll.saturating_sub(PAGE)),
            KeyCode::PageDown => self.scroll_to(self.scroll + PAGE),
            _ => {}
        }
        Outcome::Stay
    }

    /// Draws the cheatsheet: its view model, built now, through its view.
    pub fn draw(&self, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self), theme, frame);
    }
}
