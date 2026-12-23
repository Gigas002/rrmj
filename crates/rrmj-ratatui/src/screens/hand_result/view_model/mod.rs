//! The hand's result as plain values, read from the overlay's state; drawn by
//! [`super::view`].

use super::HandResult;
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::form_dialog::{self, FormLine};
use crate::widgets::key_hints;
use rrmj_i18n::t;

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
    HandResultVm {
        dialog: form_dialog::Props {
            title: t!("hand-result-title").into(),
            lines,
            hints: vec![key_hints::hint(
                keys,
                BindAction::Continue,
                t!("hint-continue"),
            )],
            width_pct: 65,
            height_pct: 55,
        },
    }
}
