//! The final scores as plain values, read from the overlay's state; drawn by
//! [`super::view`].

use rrmj_app::text::seat_name;

use super::MatchOver;
use crate::ui::input::{BindAction, Keybinds, format_chord};
use crate::widgets::form_dialog::{self, FormLine};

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
    let mut lines: Vec<FormLine> = over
        .scores()
        .iter()
        .enumerate()
        .map(|(seat, score)| FormLine::Text(format!("{}: {score}", seat_name(seat))))
        .collect();
    lines.push(FormLine::Blank);
    lines.push(FormLine::Text(format!(
        "Press {} to return to menu",
        format_chord(keys.chord(BindAction::MenuSelect))
    )));
    MatchOverVm {
        dialog: form_dialog::Props {
            title: "Match over".into(),
            lines,
            hints: Vec::new(),
            width_pct: 55,
            height_pct: 45,
        },
    }
}
