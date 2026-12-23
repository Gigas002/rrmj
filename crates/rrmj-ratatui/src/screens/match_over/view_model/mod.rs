//! The final scores as plain values, read from the overlay's state; drawn by
//! [`super::view`].

use super::MatchOver;
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::form_dialog::{self, FormLine};
use crate::widgets::key_hints;
use rrmj_i18n::t;

#[cfg(test)]
mod tests;

/// What the overlay shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchOverVm {
    /// The dialog: the seats by score and how to go on.
    pub dialog: form_dialog::Props,
}

/// The overlay's view of `over`, naming `keys`' select key.
pub fn build(over: &MatchOver, keys: &Keybinds) -> MatchOverVm {
    let lines: Vec<FormLine> = over
        .names()
        .standings(&over.scores())
        .into_iter()
        .map(|s| {
            FormLine::Text(t!(
                "match-over-place",
                place = s.place,
                seat = s.name,
                score = s.score
            ))
        })
        .collect();
    MatchOverVm {
        dialog: form_dialog::Props {
            title: t!("match-over-title").into(),
            lines,
            hints: vec![key_hints::hint(
                keys,
                BindAction::MenuSelect,
                t!("hint-main-menu"),
            )],
            width_pct: 55,
            height_pct: 45,
        },
    }
}
