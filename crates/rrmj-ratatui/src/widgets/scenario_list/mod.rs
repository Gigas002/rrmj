//! Scenario packs as menu lines: `> [calls] Chi from the left — kamicha only`, then the
//! filter in use and the keys. Drawn by [`crate::widgets::menu_frame`].

use rrmj_app::ScenarioEntry;

use crate::widgets::menu_frame::MenuLine;

#[cfg(test)]
mod tests;

/// The lines for `entries` (already filtered by `filter`) with the cursor on `selected`;
/// for none, `empty`.
pub fn props(
    entries: &[&ScenarioEntry],
    selected: usize,
    filter: Option<&str>,
    empty: Vec<MenuLine>,
) -> Vec<MenuLine> {
    if entries.is_empty() {
        return empty;
    }
    let filter = filter.map(|tag| format!("[{tag}] ")).unwrap_or_default();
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
        .chain([
            MenuLine::Blank,
            MenuLine::Hint(format!("{filter}f cycle tag filter  i import from path")),
        ])
        .collect()
}
