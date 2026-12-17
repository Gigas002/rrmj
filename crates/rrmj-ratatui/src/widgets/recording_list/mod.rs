//! Saves or replays as menu lines: `> East 2 · 3 honba — saved 12 Dec`, or what to do
//! when there are none. Drawn by [`crate::widgets::menu_frame`].

use rrmj_app::RecordingEntry;

use crate::widgets::menu_frame::MenuLine;

#[cfg(test)]
mod tests;

/// The lines for `entries` with the cursor on `selected`; for none, `empty` and how to
/// go back.
pub fn props(entries: &[RecordingEntry], selected: usize, empty: &str) -> Vec<MenuLine> {
    if entries.is_empty() {
        return vec![
            MenuLine::Text(empty.into()),
            MenuLine::Blank,
            MenuLine::Hint("Press Enter or Esc to return".into()),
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
