//! The riichi cheatsheet, over any screen: yaku with examples, scoring, the point tables,
//! the tiles. The arrows and page keys scroll; either of its keys (`?`, `y`) or Esc closes it.
//!
//! This module is its state and what keys do; [`content`] makes its lines,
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

use std::rc::Rc;

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use self::content::CheatLine;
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

/// The cheatsheet's state: its lines and the scroll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    lines: Rc<[CheatLine]>,
    scroll: usize,
}

/// Whether `key` is one of the cheatsheet's two keys.
pub fn is_its_key(key: Key, keys: &Keybinds) -> bool {
    keys.pressed(key, BindAction::RulesReference) || keys.pressed(key, BindAction::RulesAlternate)
}

impl Rules {
    /// The cheatsheet of `lines`, from the top.
    pub fn new(lines: Rc<[CheatLine]>) -> Self {
        Self { lines, scroll: 0 }
    }

    /// Its lines.
    pub fn lines(&self) -> &Rc<[CheatLine]> {
        &self.lines
    }

    /// The first line shown.
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    /// Handles `key`: its key, either of its keys, Esc or the quit key closes it; the scroll keys
    /// scroll a line or a page.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        let closes = [BindAction::Back, BindAction::Quit];
        if is_its_key(key, keys) || closes.iter().any(|action| keys.pressed(key, *action)) {
            return Outcome::Close;
        }
        self.scroll = self
            .scroll
            .saturating_add_signed(keys.scrolls(key, PAGE))
            .min(self.lines.len().saturating_sub(1));
        Outcome::Stay
    }

    /// Draws the cheatsheet: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
