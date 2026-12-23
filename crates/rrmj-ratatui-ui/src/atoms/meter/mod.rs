//! A labelled bar for a count out of a maximum: `Wall ████████░░░░ 52`.

use ratatui::text::{Line, Span};

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// A count shown as a bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meter {
    /// What it counts.
    pub label: String,
    /// The count.
    pub value: usize,
    /// The count of a full bar.
    pub max: usize,
    /// The bar's width in cells.
    pub width: usize,
}

impl Meter {
    /// A meter of `width` cells.
    pub fn new(label: impl Into<String>, value: usize, max: usize, width: usize) -> Self {
        Self {
            label: label.into(),
            value,
            max,
            width,
        }
    }

    /// The filled cells: the count's share of the width, rounded up, at most the width.
    pub fn filled(&self) -> usize {
        if self.max == 0 {
            return self.width;
        }
        self.value
            .saturating_mul(self.width)
            .div_ceil(self.max)
            .min(self.width)
    }

    /// The meter as a line: the label, the bar, the count.
    pub fn line(&self, theme: &Theme) -> Line<'static> {
        let filled = self.filled();
        let bar: String = (0..self.width)
            .map(|i| if i < filled { '█' } else { '░' })
            .collect();
        Line::from(vec![
            Span::styled(format!("{} ", self.label), theme.title_style()),
            Span::styled(format!("{bar} {}", self.value), theme.text_style()),
        ])
    }
}
