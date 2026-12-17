//! A list of recordings as plain values, read from its state; drawn by [`super::view`].

use super::{Kind, Recordings};
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::menu_frame;
use crate::widgets::recording_list;

#[cfg(test)]
mod tests;

/// What the list shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingsVm {
    /// The frame: title, recordings, hints.
    pub frame: menu_frame::Props,
}

/// The list's view of `list`, its hints naming `keys`' keys.
pub fn build(list: &Recordings, keys: &Keybinds) -> RecordingsVm {
    let (title, empty) = match list.kind() {
        Kind::Saves => ("Load game", "No in-progress saves."),
        Kind::Replays => ("Replays", "No finished replays."),
    };
    let mut hints = menu_frame::menu_hints(keys);
    hints.insert(2, menu_frame::hint(keys, BindAction::Back, "back"));
    RecordingsVm {
        frame: menu_frame::Props {
            title: title.into(),
            lines: recording_list::props(list.entries(), list.selected(), empty),
            hints,
        },
    }
}
