//! The hand's result as plain values, read from the overlay's state; drawn by
//! [`super::view`].

use super::HandResult;
use crate::ui::input::{BindAction, Keybinds, format_chord};
use crate::widgets::form_dialog::{self, FormLine};

#[cfg(test)]
mod tests;

/// What the overlay shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandResultVm {
    /// The dialog: the summary and how to go on.
    pub dialog: form_dialog::Props,
}

/// The overlay's view of `result`, naming `keys`' continue key.
pub fn build(result: &HandResult, keys: &Keybinds) -> HandResultVm {
    let summary = result.summary();
    let mut lines = vec![FormLine::Text(summary.title.clone())];
    lines.extend(summary.lines.iter().cloned().map(FormLine::Text));
    lines.push(FormLine::Blank);
    lines.push(FormLine::Text(format!(
        "Press {} to continue",
        format_chord(keys.chord(BindAction::Continue))
    )));
    HandResultVm {
        dialog: form_dialog::Props {
            title: "Hand result".into(),
            lines,
            hints: Vec::new(),
            width_pct: 65,
            height_pct: 55,
        },
    }
}
