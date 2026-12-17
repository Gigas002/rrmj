//! The pause menu as plain values, read from its state; drawn by [`super::view`].

use super::{Item, Pause};
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::form_dialog::{self, FormLine};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// What the menu shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauseVm {
    /// The dialog: the entries and the hints.
    pub dialog: form_dialog::Props,
}

/// The menu's view of `pause`, its hints naming `keys`' keys.
pub fn build(pause: &Pause, keys: &Keybinds) -> PauseVm {
    let mut lines = vec![FormLine::Text("Game paused".into()), FormLine::Blank];
    lines.extend(Item::ALL.iter().map(|item| FormLine::Item {
        label: item.label().into(),
        selected: *item == pause.selected(),
    }));
    PauseVm {
        dialog: form_dialog::Props {
            title: "Pause".into(),
            lines,
            hints: vec![
                key_hints::pair(keys, BindAction::MenuUp, BindAction::MenuDown, "navigate"),
                key_hints::hint(keys, BindAction::MenuSelect, "select"),
                key_hints::hint(keys, BindAction::Back, "resume"),
            ],
            width_pct: 60,
            height_pct: 40,
        },
    }
}
