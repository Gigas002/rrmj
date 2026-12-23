//! A list of recordings as plain values, read from its state; drawn by [`super::view`].

use super::{Kind, Recordings};
use crate::ui::input::Keybinds;
use crate::widgets::recording_list;
use crate::widgets::{key_hints, menu_frame};
use rrmj_i18n::t;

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
        Kind::Saves => (t!("saves-title"), t!("saves-none")),
        Kind::Replays => (t!("replays-title"), t!("replays-none")),
    };
    RecordingsVm {
        frame: menu_frame::Props {
            title: title.into(),
            lines: recording_list::props(list.entries(), list.selected(), empty, keys),
            hints: key_hints::list(keys),
        },
    }
}
