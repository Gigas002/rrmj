//! The pause menu, over the table: the match holds while it is open. Resume, save the
//! match to a file, go back to the main menu, or quit.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Pause ─────────────────────────┐
//! │ Game paused                    │
//! │                                │
//! │ > Resume                       │
//! │   Save game…                   │
//! │   Return to main menu          │
//! │   Quit application             │
//! │                                │
//! │ Up/Down navigate  Enter select │
//! └────────────────────────────────┘
//! ```

use ratatui::Frame;
use rrmj_i18n::t;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// An entry of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// Back to the table.
    Resume,
    /// Save the match to a file.
    Save,
    /// Leave for the main menu.
    MainMenu,
    /// Quit.
    Quit,
}

impl Item {
    /// Every entry, in order.
    pub const ALL: [Self; 4] = [Self::Resume, Self::Save, Self::MainMenu, Self::Quit];

    /// What the entry says.
    pub fn label(self) -> &'static str {
        match self {
            Self::Resume => t!("pause-resume"),
            Self::Save => t!("pause-save"),
            Self::MainMenu => t!("pause-main-menu"),
            Self::Quit => t!("pause-quit"),
        }
    }
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Close the menu.
    Resume,
    /// Ask where to save the match.
    Save,
    /// Leave for the main menu.
    MainMenu,
    /// Quit.
    Quit,
}

/// The menu's state: the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pause {
    selected: Item,
}

impl Default for Pause {
    fn default() -> Self {
        Self::at(Item::Resume)
    }
}

impl Pause {
    /// The menu with the cursor on `item`.
    pub fn at(item: Item) -> Self {
        Self { selected: item }
    }

    /// The entry under the cursor.
    pub fn selected(&self) -> Item {
        self.selected
    }

    fn step(&mut self, by: usize) {
        let all = Item::ALL;
        let at = all.iter().position(|i| *i == self.selected).unwrap_or(0);
        self.selected = all[(at + by) % all.len()];
    }

    /// Handles `key`: the cursor moves (wrapping), an entry is chosen, Esc resumes; the
    /// main-menu and quit keys leave from here too.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.pressed(key, BindAction::MainMenu) {
            return Outcome::MainMenu;
        }
        if keys.pressed(key, BindAction::Back) {
            return Outcome::Resume;
        }
        if keys.activates(key) {
            return match self.selected {
                Item::Resume => Outcome::Resume,
                Item::Save => Outcome::Save,
                Item::MainMenu => Outcome::MainMenu,
                Item::Quit => Outcome::Quit,
            };
        }
        if keys.pressed(key, BindAction::MenuUp) {
            self.step(Item::ALL.len() - 1);
        } else if keys.pressed(key, BindAction::MenuDown) {
            self.step(1);
        } else if keys.pressed(key, BindAction::Quit) {
            return Outcome::Quit;
        }
        Outcome::Stay
    }

    /// Draws the menu: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
