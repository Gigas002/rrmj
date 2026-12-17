//! The standings as plain values, read from what the human's seat sees; drawn by
//! [`super::view`].

use rrmj_core::agent::PlayerView;

use crate::ui::input::{BindAction, Keybinds, format_chord};
use crate::widgets::seat_panel::seat_label;

#[cfg(test)]
mod tests;

/// A seat's place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// From 1.
    pub place: usize,
    /// The seat's name, with `(dealer, you)` as they apply.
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
    let mut ranked: Vec<(usize, i32)> = view.scores.iter().copied().enumerate().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let standings = ranked
        .into_iter()
        .enumerate()
        .map(|(rank, (seat, score))| {
            let mut tags = Vec::new();
            if seat == view.dealer {
                tags.push("dealer");
            }
            if seat == view.seat {
                tags.push("you");
            }
            let tags = if tags.is_empty() {
                String::new()
            } else {
                format!("  ({})", tags.join(", "))
            };
            Standing {
                place: rank + 1,
                name: format!("{}{tags}", seat_label(seat, view.seat)),
                score,
                you: seat == view.seat,
            }
        })
        .collect();
    let key = |action| format_chord(keys.chord(action));
    ScoresVm {
        header: format!(
            "{} round {}-{}  honba {}  riichi sticks {}",
            view.round_wind.as_str().to_uppercase(),
            view.kyoku,
            view.dealer + 1,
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
