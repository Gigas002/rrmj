//! The main menu: where the game starts.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ rrmj ──────────────────────────────┐
//! │        ██████  ██████  ███ ...     │
//! └────────────────────────────────────┘
//! ┌ Main menu ─────────────────────────┐
//! │           > Start game             │
//! │             Load game              │
//! │             Replays                │
//! │             Scenarios              │
//! │             Settings               │
//! │             Exit                   │
//! └────────────────────────────────────┘
//!   Up/Down navigate  Enter select  h help  ? rules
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
    /// A new match: the setup.
    NewGame,
    /// The in-progress saves.
    Saves,
    /// The finished matches.
    Replays,
    /// Scenario packs.
    Scenarios,
    /// The repository's scenarios (debug builds).
    #[cfg(feature = "debug-menu")]
    Debug,
    /// The preferences.
    Settings,
    /// Quit.
    Exit,
}

impl Item {
    /// Every entry, in order.
    pub fn all() -> Vec<Self> {
        vec![
            Self::NewGame,
            Self::Saves,
            Self::Replays,
            Self::Scenarios,
            #[cfg(feature = "debug-menu")]
            Self::Debug,
            Self::Settings,
            Self::Exit,
        ]
    }

    /// What the entry says.
    pub fn label(self) -> &'static str {
        match self {
            Self::NewGame => t!("menu-new-game"),
            Self::Saves => t!("menu-saves"),
            Self::Replays => t!("menu-replays"),
            Self::Scenarios => t!("menu-scenarios"),
            #[cfg(feature = "debug-menu")]
            Self::Debug => t!("menu-debug"),
            Self::Settings => t!("menu-settings"),
            Self::Exit => t!("menu-exit"),
        }
    }
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// An entry was chosen.
    Chosen(Item),
    /// The quit key.
    Quit,
}

/// The main menu's state: the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainMenu {
    items: Vec<Item>,
    selected: usize,
}

impl Default for MainMenu {
    fn default() -> Self {
        Self::at(Item::NewGame)
    }
}

impl MainMenu {
    /// The menu with the cursor on `item`: where a list returns to.
    pub fn at(item: Item) -> Self {
        let items = Item::all();
        let selected = items.iter().position(|i| *i == item).unwrap_or(0);
        Self { items, selected }
    }

    /// The entries.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The entry under the cursor.
    pub fn selected(&self) -> Item {
        self.items[self.selected]
    }

    /// Handles `key`: the cursor moves, an entry is chosen, or the player quits.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        if keys.activates(key) {
            return Outcome::Chosen(self.selected());
        }
        if keys.pressed(key, BindAction::MenuUp) {
            self.selected = self.selected.saturating_sub(1);
        } else if keys.pressed(key, BindAction::MenuDown) {
            self.selected = (self.selected + 1).min(self.items.len() - 1);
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
