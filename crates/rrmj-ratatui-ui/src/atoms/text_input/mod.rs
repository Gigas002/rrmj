//! A line of text being typed, with a cursor block at its end: `~/saves/match.json█`.

use ratatui::style::Modifier;
use ratatui::text::{Line, Span};

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// Text being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextInput {
    /// The text so far.
    pub value: String,
    /// Whether it has the focus (shows the cursor).
    pub focused: bool,
}

impl TextInput {
    /// An input with focus.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            focused: true,
        }
    }

    /// The input as a line: the text, then a cursor block while focused.
    pub fn line(&self, theme: &Theme) -> Line<'static> {
        let mut spans = vec![Span::styled(self.value.clone(), theme.text_style())];
        if self.focused {
            spans.push(Span::styled(
                " ",
                theme.text_style().add_modifier(Modifier::REVERSED),
            ));
        }
        Line::from(spans)
    }
}
