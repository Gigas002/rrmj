//! The match in play: the playfield seen from the human's seat, what the human may do,
//! and a status line. The match itself is the root's (`rrmj_app::Match`); this screen's
//! state is what the human is choosing and the cursor in it, and its keys turn into the
//! action to play, or into leaving.
//!
//! This module is its state and what keys do; [`view_model`] reads it, with the match's
//! values, into plain values, [`view`] draws them.
//!
//! ```text
//! ┌─────────────── (the playfield) ─────────────────┐
//! └─────────────────────────────────────────────────┘
//! ┌ Actions ────────────────────────────────────────┐
//! │ Riichi (i)  Discard (d)                         │
//! └─────────────────────────────────────────────────┘
//! Your decision — pick discard  Match started
//! ```

use ratatui::Frame;
use rrmj_app::ActionMenu;
use rrmj_core::action::{Action, KanIntent};
use rrmj_i18n::t;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};
use crate::widgets::action_bar::Choosing;

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// What the human is choosing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Nothing: an action key acts or starts a choice.
    #[default]
    Normal,
    /// The tile to discard.
    Discard,
    /// The tile to discard with riichi.
    Riichi,
    /// The tile to declare a closed kan of.
    ClosedKan,
    /// The pon to add a fourth tile to.
    AddedKan,
    /// The chi to call.
    Chi,
}

impl Mode {
    /// What the status line calls it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => t!("mode-normal"),
            Self::Discard => t!("mode-discard"),
            Self::Riichi => t!("mode-riichi"),
            Self::ClosedKan => t!("mode-closed-kan"),
            Self::AddedKan => t!("mode-added-kan"),
            Self::Chi => t!("mode-chi"),
        }
    }
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Play this action for the human.
    Act(Action),
    /// Open the pause menu.
    Pause,
    /// Leave for the main menu.
    MainMenu,
    /// The quit key.
    Quit,
}

/// The table's state: what the human is choosing, and the cursor in it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Table {
    mode: Mode,
    cursor: usize,
}

impl Table {
    /// What the human is choosing.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The cursor in the choice.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Back to choosing nothing: after an action is played, by the human or by the clock.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The choice as the action bar shows it.
    pub fn choosing(&self) -> Choosing {
        match self.mode {
            Mode::Normal => Choosing::Nothing,
            Mode::Discard | Mode::Riichi | Mode::ClosedKan => Choosing::Tile,
            Mode::AddedKan => Choosing::AddedKan(self.cursor),
            Mode::Chi => Choosing::Chi(self.cursor),
        }
    }

    fn choose(&mut self, mode: Mode) {
        self.mode = mode;
        self.cursor = 0;
    }

    /// Moves the cursor by `delta` through the `menu`'s choices, wrapping.
    fn step(&mut self, delta: isize, menu: &ActionMenu) {
        let len = match self.mode {
            Mode::Normal => 0,
            Mode::Discard => menu.discards.len(),
            Mode::Riichi => menu.riichi.len(),
            Mode::ClosedKan => menu.closed_kans.len(),
            Mode::AddedKan => menu.kakan.len(),
            Mode::Chi => menu.chi.len(),
        };
        if len > 0 {
            let len = len as isize;
            self.cursor = (self.cursor as isize + delta).rem_euclid(len) as usize;
        }
    }

    /// The action the cursor picks in `menu`, if any.
    fn picked(&self, menu: &ActionMenu) -> Option<Action> {
        let at = self.cursor;
        match self.mode {
            Mode::Normal => None,
            Mode::Discard => menu.discards.get(at).map(|t| Action::Discard(*t)),
            Mode::Riichi => menu.riichi.get(at).map(|t| Action::Riichi { discard: *t }),
            Mode::ClosedKan => menu
                .closed_kans
                .get(at)
                .map(|t| Action::Kan(KanIntent::Closed { tile: *t })),
            Mode::AddedKan => menu
                .kakan
                .get(at)
                .map(|m| Action::Kan(KanIntent::Added { meld_index: *m })),
            Mode::Chi => menu.chi.get(at).map(|tiles| Action::Chi { tiles: *tiles }),
        }
    }

    /// Handles `key` with `menu` the human's legal actions and `human_turn` whether the
    /// human must decide: an action key plays its action or starts choosing (a tile, a
    /// pon, a chi; with only one to choose, it plays it), the arrows move the cursor,
    /// Enter plays what it is on, Esc cancels a choice or pauses; the main-menu and quit
    /// keys leave.
    pub fn key(
        &mut self,
        key: Key,
        keys: &Keybinds,
        menu: &ActionMenu,
        human_turn: bool,
    ) -> Outcome {
        let pressed = |action| keys.pressed(key, action);
        if pressed(BindAction::MainMenu) {
            return Outcome::MainMenu;
        }
        if pressed(BindAction::Back) && (self.mode == Mode::Normal || !human_turn) {
            return Outcome::Pause;
        }
        if pressed(BindAction::Quit) {
            return Outcome::Quit;
        }
        if !human_turn {
            return Outcome::Stay;
        }
        if keys.activates(key) {
            return self.picked(menu).map_or(Outcome::Stay, Outcome::Act);
        }
        let act = |action| Outcome::Act(action);
        if pressed(BindAction::Back) {
            self.reset();
        } else if pressed(BindAction::Pass) && menu.can_pass {
            return act(Action::Pass);
        } else if pressed(BindAction::Ron) && menu.can_ron {
            return act(Action::Ron);
        } else if pressed(BindAction::Pon) && menu.can_pon {
            return act(Action::Pon);
        } else if pressed(BindAction::OpenKan) && menu.can_open_kan {
            return act(Action::Kan(KanIntent::Open));
        } else if pressed(BindAction::Tsumo) && menu.can_tsumo {
            return act(Action::Tsumo);
        } else if pressed(BindAction::AbortNineTerminals) && menu.can_abort_nine_terminals {
            return act(Action::AbortiveNineTerminals);
        } else if pressed(BindAction::Riichi) && !menu.riichi.is_empty() {
            self.choose(Mode::Riichi);
        } else if pressed(BindAction::ClosedKan) && !menu.closed_kans.is_empty() {
            self.choose(Mode::ClosedKan);
        } else if pressed(BindAction::Kakan) && !menu.kakan.is_empty() {
            if let [meld_index] = menu.kakan[..] {
                return act(Action::Kan(KanIntent::Added { meld_index }));
            }
            self.choose(Mode::AddedKan);
        } else if pressed(BindAction::Chi) && !menu.chi.is_empty() {
            if let [tiles] = menu.chi[..] {
                return act(Action::Chi { tiles });
            }
            if self.mode == Mode::Chi {
                self.step(1, menu);
            } else {
                self.choose(Mode::Chi);
            }
        } else if pressed(BindAction::Discard) && !menu.discards.is_empty() {
            self.choose(Mode::Discard);
        } else if pressed(BindAction::TilePrev) {
            self.step(-1, menu);
        } else if pressed(BindAction::TileNext) {
            self.step(1, menu);
        }
        Outcome::Stay
    }

    /// Draws the table: its view model, built now from it and the match's `data`, through
    /// its view.
    pub fn draw(
        &self,
        data: &view_model::TableData<'_>,
        keys: &Keybinds,
        theme: &Theme,
        frame: &mut Frame,
    ) {
        view::draw(&view_model::build(self, data, keys), theme, frame);
    }
}
