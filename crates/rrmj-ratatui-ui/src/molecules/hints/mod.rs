//! The key hints line: `↑/↓ navigate  enter select  esc back`, a row of [`Hint`] atoms.
//! Hints that don't fit are dropped from the end, never cut.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

use crate::atoms::hint::Hint;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// A line of hints.
#[derive(Debug, Clone)]
pub struct Hints<'a> {
    hints: &'a [Hint],
    theme: &'a Theme,
}

impl<'a> Hints<'a> {
    /// The hints, in order.
    pub fn new(hints: &'a [Hint], theme: &'a Theme) -> Self {
        Self { hints, theme }
    }

    /// The hints as one line, as many as fit in `width` cells; all of them for `None`.
    pub fn line(&self, width: Option<usize>) -> Line<'static> {
        let mut spans = Vec::new();
        let mut used = 0;
        for hint in self.hints {
            let gap = if spans.is_empty() { 0 } else { 2 };
            let needed = gap + hint.width();
            if width.is_some_and(|width| used + needed > width) {
                break;
            }
            used += needed;
            if gap > 0 {
                spans.push(Span::raw("  "));
            }
            spans.extend(hint.spans(self.theme));
        }
        Line::from(spans)
    }
}

impl Widget for Hints<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.line(Some(usize::from(area.width))).render(area, buf);
    }
}
