//! The path prompt as plain values, read from its state; drawn by [`super::view`].

use rrmj_ratatui_ui::atoms::text_input::TextInput;

use super::{PathPrompt, Purpose};
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::form_dialog::{self, FormLine};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// What the prompt shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathPromptVm {
    /// The dialog: what the path is for, the path, the hints.
    pub dialog: form_dialog::Props,
}

/// The prompt's view of `prompt`, its hints naming `keys`' keys.
pub fn build(prompt: &PathPrompt, keys: &Keybinds) -> PathPromptVm {
    let (title, about, verb) = match prompt.purpose() {
        Purpose::Save => (
            "Save game",
            "Save in-progress game (game_status = in_progress).",
            "save",
        ),
        Purpose::Import => (
            "Import scenario",
            "Load a scenario JSON from any path (community packs or your own).",
            "import",
        ),
    };
    PathPromptVm {
        dialog: form_dialog::Props {
            title: title.into(),
            lines: vec![
                FormLine::Text(about.into()),
                FormLine::Blank,
                FormLine::Input(TextInput::new(prompt.path())),
            ],
            hints: vec![
                key_hints::hint(keys, BindAction::MenuSelect, verb),
                key_hints::hint(keys, BindAction::Back, "cancel"),
            ],
            width_pct: 72,
            height_pct: 30,
        },
    }
}
