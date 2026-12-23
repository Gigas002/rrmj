//! Saves or replays as menu lines: `> East 2 · 3 honba — saved 12 Dec`, or what to do
//! when there are none. Drawn by [`crate::widgets::menu_frame`].

use rrmj_app::RecordingEntry;
use rrmj_i18n::t;

use crate::ui::input::{BindAction, Keybinds, format_chord};
use crate::widgets::menu_frame::MenuLine;

#[cfg(test)]
mod tests;

/// The lines for `entries` with the cursor on `selected`; for none, `empty` and which of
/// `keys`' keys go back.
pub fn props(
    entries: &[RecordingEntry],
    selected: usize,
    empty: &str,
    keys: &Keybinds,
) -> Vec<MenuLine> {
    if entries.is_empty() {
        let key = |action| format_chord(keys.chord(action));
        return vec![
            MenuLine::Text(empty.into()),
            MenuLine::Blank,
            MenuLine::Hint(t!(
                "list-return",
                select = key(BindAction::MenuSelect),
                back = key(BindAction::Back)
            )),
        ];
    }
    entries
        .iter()
        .enumerate()
        .map(|(i, entry)| MenuLine::Item {
            label: entry.label.clone(),
            detail: Some(entry.detail.clone()),
            selected: i == selected,
        })
        .collect()
}
