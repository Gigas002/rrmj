//! A menu: [`MenuItem`] atoms one per line, the cursor on one of them.

use ratatui::text::Line;

use crate::atoms::menu_item::MenuItem;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// The lines of a menu of `labels` with the cursor on `selected`.
pub fn lines<S: AsRef<str>>(labels: &[S], selected: usize, theme: &Theme) -> Vec<Line<'static>> {
    labels
        .iter()
        .enumerate()
        .map(|(i, label)| MenuItem::new(label.as_ref(), i == selected).line(theme))
        .collect()
}
