//! One menu entry: `> Start game` when selected, `  Load game` otherwise. A list of them
//! is the [`crate::molecules::menu`] molecule.

use ratatui::text::{Line, Span};

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// A menu entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    /// What it says.
    pub label: String,
    /// Whether the cursor is on it.
    pub selected: bool,
}

impl MenuItem {
    /// An entry, selected or not.
    pub fn new(label: impl Into<String>, selected: bool) -> Self {
        Self {
            label: label.into(),
            selected,
        }
    }

    /// The entry as a line: a cursor mark or two spaces, then the label.
    pub fn line(&self, theme: &Theme) -> Line<'static> {
        let (mark, style) = if self.selected {
            ("> ", theme.menu_selected_style())
        } else {
            ("  ", theme.text_style())
        };
        Line::from(Span::styled(format!("{mark}{}", self.label), style))
    }
}
