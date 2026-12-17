//! Scenario packs: the player's (`scenarios_dir`), or in debug builds the repository's
//! (`examples/scenarios`). Enter picks the seat and starts one; `f` cycles a tag filter;
//! `i` imports one from a path; Esc goes back to the main menu.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Scenarios ─────────────────────────────────┐
//! │ > [calls] Chi from the left — kamicha only │
//! │   [yaku] Pinfu ron — ryanmen wait          │
//! │                                            │
//! │ [calls] f cycle tag filter  i import       │
//! └────────────────────────────────────────────┘
//!   Up/Down navigate  Enter select  Esc back  h help  ? rules
//! ```

use std::path::PathBuf;

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use rrmj_app::ScenarioEntry;
use rrmj_app::scenarios;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::screens::main_menu::Item;
use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// Whose scenarios.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The player's, in this directory.
    Player(PathBuf),
    /// The repository's fixtures (debug builds).
    #[cfg(feature = "debug-menu")]
    Debug,
}

impl Source {
    /// The main menu's entry for this list: where Esc goes back to.
    pub fn item(&self) -> Item {
        match self {
            Self::Player(_) => Item::Scenarios,
            #[cfg(feature = "debug-menu")]
            Self::Debug => Item::Debug,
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
    /// A scenario was chosen.
    Open(ScenarioEntry),
    /// Import one from a path.
    Import,
    /// The quit key.
    Quit,
}

/// The list's state: the scenarios, the tag filter and the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenarios {
    source: Source,
    entries: Vec<ScenarioEntry>,
    filter: Option<String>,
    selected: usize,
}

impl Scenarios {
    /// `entries` from `source`, unfiltered, the cursor on the first.
    pub fn new(source: Source, entries: Vec<ScenarioEntry>) -> Self {
        Self {
            source,
            entries,
            filter: None,
            selected: 0,
        }
    }

    /// Whose scenarios these are.
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// The tag shown, if any.
    pub fn filter(&self) -> Option<&str> {
        self.filter.as_deref()
    }

    /// The scenarios the filter lets through, in order.
    pub fn shown(&self) -> Vec<&ScenarioEntry> {
        scenarios::filter_by_tag(&self.entries, self.filter.as_deref())
    }

    /// The cursor's index among [`Scenarios::shown`].
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Replaces the list (after an import), keeping the filter; the cursor goes to the top.
    pub fn reload(&mut self, entries: Vec<ScenarioEntry>) {
        self.entries = entries;
        self.selected = 0;
    }

    /// The next tag filter: none, then each tag in order, then none again.
    fn cycle_filter(&mut self) {
        let tags = scenarios::all_tags(&self.entries);
        self.filter = match &self.filter {
            None => tags.first().cloned(),
            Some(current) => tags
                .iter()
                .position(|t| t == current)
                .and_then(|i| tags.get(i + 1).cloned()),
        };
        self.selected = 0;
    }

    /// Handles `key`: the cursor moves, the filter cycles (`f`), a scenario is chosen,
    /// an import asked for (`i`), the list closes (Esc, or Enter when nothing is shown),
    /// or the player quits.
    pub fn key(&mut self, key: Key, keys: &Keybinds) -> Outcome {
        match key.code {
            KeyCode::Char('i') => return Outcome::Import,
            KeyCode::Char('f') => {
                self.cycle_filter();
                return Outcome::Stay;
            }
            _ => {}
        }
        if keys.pressed(key, BindAction::Back) {
            return Outcome::Back;
        }
        let shown = self.shown().len();
        if keys.activates(key) {
            return self
                .shown()
                .get(self.selected)
                .map_or(Outcome::Back, |entry| Outcome::Open((*entry).clone()));
        }
        if keys.pressed(key, BindAction::MenuUp) {
            self.selected = self.selected.saturating_sub(1);
        } else if keys.pressed(key, BindAction::MenuDown) {
            self.selected = (self.selected + 1).min(shown.saturating_sub(1));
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
