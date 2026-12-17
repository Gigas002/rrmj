//! A piece of text in a [`Tone`]: `Dora`, `navigate`, `-8000`.

use ratatui::text::Span;

use crate::tokens::theme::Theme;
use crate::tokens::tone::Tone;

#[cfg(test)]
mod tests;

/// Text and its tone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    /// What it says.
    pub text: String,
    /// What it means.
    pub tone: Tone,
}

impl Label {
    /// `text` in `tone`.
    pub fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }

    /// The label as a span.
    pub fn span(&self, theme: &Theme) -> Span<'static> {
        Span::styled(self.text.clone(), self.tone.style(theme, false))
    }
}
