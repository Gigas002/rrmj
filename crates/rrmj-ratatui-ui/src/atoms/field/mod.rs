//! One setting: `> Turn timer: 30 s`, the cursor before it and the value highlighted while
//! selected. A list of them
//! is the [`crate::molecules::form`] molecule.

use ratatui::text::{Line, Span};

use crate::atoms::menu_item::cursor;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// A labelled value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// What it is.
    pub label: String,
    /// Its value as shown.
    pub value: String,
    /// Whether the cursor is on it.
    pub selected: bool,
}

impl Field {
    /// A field, selected or not.
    pub fn new(label: impl Into<String>, value: impl Into<String>, selected: bool) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            selected,
        }
    }

    /// The field as a line: the cursor or its room, the label and a colon, the value.
    pub fn line(&self, theme: &Theme) -> Line<'static> {
        let value = if self.selected {
            theme.menu_selected_style()
        } else {
            theme.text_style()
        };
        Line::from(vec![
            Span::raw(format!("{}{}: ", cursor(self.selected), self.label)),
            Span::styled(self.value.clone(), value),
        ])
    }
}
