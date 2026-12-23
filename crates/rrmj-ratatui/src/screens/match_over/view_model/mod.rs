//! The final scores as plain values, read from the overlay's state; drawn by
//! [`super::view`].

use rrmj_app::text::seat_name;

use super::MatchOver;
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::form_dialog::{self, FormLine};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// What the overlay shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchOverVm {
    /// The dialog: a score per seat and how to go on.
    pub dialog: form_dialog::Props,
}

/// The overlay's view of `over`, naming `keys`' select key.
pub fn build(over: &MatchOver, keys: &Keybinds) -> MatchOverVm {
    let lines: Vec<FormLine> = over
        .scores()
        .iter()
        .enumerate()
        .map(|(seat, score)| FormLine::Text(format!("{}: {score}", seat_name(seat))))
        .collect();
    MatchOverVm {
        dialog: form_dialog::Props {
            title: "Match over".into(),
            lines,
            hints: vec![key_hints::hint(keys, BindAction::MenuSelect, "main menu")],
            width_pct: 55,
            height_pct: 45,
        },
    }
}
