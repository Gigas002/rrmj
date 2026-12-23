//! Scenario packs as menu lines: `> [calls] Chi from the left — kamicha only`. Drawn by
//! [`crate::widgets::menu_frame`].

use rrmj_app::ScenarioEntry;

use crate::widgets::menu_frame::MenuLine;

#[cfg(test)]
mod tests;

/// The lines for `entries` with the cursor on `selected`; for none, `empty`.
pub fn props(entries: &[&ScenarioEntry], selected: usize, empty: Vec<MenuLine>) -> Vec<MenuLine> {
    if entries.is_empty() {
        return empty;
    }
    entries
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let tags = if entry.tags.is_empty() {
                String::new()
            } else {
                format!("[{}] ", entry.tags.join(","))
            };
            MenuLine::Item {
                label: format!("{tags}{}", entry.title),
                detail: Some(entry.description.clone()),
                selected: i == selected,
            }
        })
        .collect()
}
