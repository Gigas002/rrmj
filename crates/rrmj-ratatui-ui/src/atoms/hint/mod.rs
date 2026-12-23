//! One key hint: a key's name and what it does (`q quit`), greyed out when it can't be
//! used now. A line of them is the [`crate::molecules::hints`] molecule.

use ratatui::text::Span;

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// One hint: a key's name and what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    /// The key as shown (`enter`, `q`, `↑/↓`).
    pub key: String,
    /// What it does.
    pub label: String,
    /// Whether it can be used now.
    pub enabled: bool,
}

impl Hint {
    /// A usable hint.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            enabled: true,
        }
    }

    /// The hint, greyed out unless `enabled`.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Its width in cells: the key, a space, the label.
    pub fn width(&self) -> usize {
        self.key.chars().count() + 1 + self.label.chars().count()
    }

    /// Its spans: the key (bold when usable), then the label, in the hint style.
    pub fn spans(&self, theme: &Theme) -> [Span<'static>; 2] {
        let label = theme.hint_style();
        let key = if self.enabled {
            theme
                .hint_style()
                .add_modifier(ratatui::style::Modifier::BOLD)
        } else {
            theme.muted_style()
        };
        let label = if self.enabled {
            label
        } else {
            theme.muted_style()
        };
        [
            Span::styled(self.key.clone(), key),
            Span::styled(format!(" {}", self.label), label),
        ]
    }
}
