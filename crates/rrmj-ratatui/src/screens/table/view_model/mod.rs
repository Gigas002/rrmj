//! The table as plain values, read from its state and the match's; drawn by
//! [`super::view`].

use rrmj_app::ActionMenu;
use rrmj_core::agent::PlayerView;
use rrmj_core::tile::Tile;
use rrmj_i18n::t;

use super::{Mode, Table};
use crate::ui::input::Keybinds;
use crate::widgets::action_bar;
use crate::widgets::playfield::{self, Board};

#[cfg(test)]
mod tests;

/// The match's values the table shows.
#[derive(Debug, Clone)]
pub struct TableData<'a> {
    /// What the human's seat sees.
    pub view: &'a PlayerView,
    /// Tiles left in the live wall.
    pub live_remaining: usize,
    /// Whose turn it is.
    pub turn_seat: Option<usize>,
    /// The human's legal actions.
    pub menu: &'a ActionMenu,
    /// Whether the human must decide now.
    pub pending: bool,
    /// The human's time left, if it is timed.
    pub timer: Option<String>,
    /// Whether the human can't ron.
    pub furiten: bool,
    /// Whether red fives are dora.
    pub aka_dora: bool,
    /// The last thing that happened.
    pub message: &'a str,
}

/// What the table shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableVm {
    /// The table.
    pub playfield: playfield::Props,
    /// What the human may do.
    pub actions: action_bar::Props,
    /// Whose decision it is.
    pub status: String,
    /// The last thing that happened.
    pub message: String,
}

/// The index in the sorted `hand` of the `index`th of `choices`: copies of a tile are
/// told apart by how many came before.
pub fn hand_index(hand: &[Tile], choices: &[Tile], index: usize) -> Option<usize> {
    let tile = choices.get(index)?;
    let nth = choices[..index].iter().filter(|t| *t == tile).count();
    hand.iter()
        .enumerate()
        .filter(|(_, h)| *h == tile)
        .nth(nth)
        .map(|(i, _)| i)
}

/// The table's view of `table` and the match's `data`, naming `keys`' keys.
pub fn build(table: &Table, data: &TableData<'_>, keys: &Keybinds) -> TableVm {
    let choices = match table.mode() {
        Mode::Discard => Some(&data.menu.discards),
        Mode::Riichi => Some(&data.menu.riichi),
        Mode::ClosedKan => Some(&data.menu.closed_kans),
        _ => None,
    };
    let hand = playfield::sorted_hand(data.view);
    let selected = choices.and_then(|choices| hand_index(&hand, choices, table.cursor()));
    let board = Board {
        view: data.view,
        live_remaining: data.live_remaining,
        turn_seat: data.turn_seat,
        selected,
        recent_discard: playfield::recent_opponent_discard(data.view),
        furiten: data.furiten,
        aka_dora: data.aka_dora,
    };
    TableVm {
        playfield: playfield::props(&board),
        actions: action_bar::props(
            data.menu,
            data.pending,
            table.choosing(),
            data.timer.clone(),
            keys,
        ),
        status: if data.pending {
            t!("decision", mode = table.mode().label())
        } else {
            action_bar::waiting(keys)
        },
        message: data.message.into(),
    }
}
