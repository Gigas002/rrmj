//! The standings as plain values, read from what the human's seat sees; drawn by
//! [`super::view`].

use rrmj_app::text::{SeatNames, hand_label};
use rrmj_core::agent::PlayerView;

use crate::ui::input::{BindAction, Keybinds, format_chord};

#[cfg(test)]
mod tests;

/// A seat's place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// From 1.
    pub place: usize,
    /// The seat's name: `South (You)`.
    pub name: String,
    /// Its score.
    pub score: i32,
    /// Whether it is the human's.
    pub you: bool,
}

/// What the standings show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoresVm {
    /// The round, honba and sticks.
    pub header: String,
    /// The seats, first to last (ties by seat).
    pub standings: Vec<Standing>,
    /// How to close.
    pub footer: String,
}

/// The standings of what `view` sees, naming `keys`' keys.
pub fn build(view: &PlayerView, keys: &Keybinds) -> ScoresVm {
    let standings = SeatNames::new(view.dealer, view.seat)
        .standings(&view.scores)
        .into_iter()
        .map(|standing| Standing {
            you: standing.seat == view.seat,
            place: standing.place,
            name: standing.name,
            score: standing.score,
        })
        .collect();
    let key = |action| format_chord(keys.chord(action));
    ScoresVm {
        header: format!(
            "{} · honba {} · riichi sticks {}",
            hand_label(view.round_wind, view.kyoku),
            view.honba,
            view.table_riichi_sticks,
        ),
        standings,
        footer: format!(
            "{} or {} to close",
            key(BindAction::Scores),
            key(BindAction::Back)
        ),
    }
}
