//! One menu entry: `> Start game` when selected, `  Load game` otherwise.

use ratatui::text::{Line, Span};

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// What precedes an entry: the cursor's mark, or its room.
pub fn cursor(selected: bool) -> &'static str {
    if selected { "> " } else { "  " }
}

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
        let style = if self.selected {
            theme.menu_selected_style()
        } else {
            theme.text_style()
        };
        let mark = cursor(self.selected);
        Line::from(Span::styled(format!("{mark}{}", self.label), style))
    }
}
