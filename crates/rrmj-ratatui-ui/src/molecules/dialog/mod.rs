//! A dialog: a bordered, titled box centred over what is behind it, which it clears, with
//! wrapped lines inside.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Widget, Wrap};

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// A rectangle `width` × `height` (clamped to `area`) in the middle of `area`.
pub fn centered(width: u16, height: u16, area: Rect) -> Rect {
    let width = width.clamp(1, area.width.max(1));
    let height = height.clamp(1, area.height.max(1));
    let [_, row, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(height),
        Constraint::Fill(1),
    ])
    .areas(area);
    let [_, cell, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(width),
        Constraint::Fill(1),
    ])
    .areas(row);
    cell
}

/// A rectangle sized as percentages of `area`, in its middle.
pub fn centered_percent(width_pct: u16, height_pct: u16, area: Rect) -> Rect {
    centered(
        area.width.saturating_mul(width_pct) / 100,
        area.height.saturating_mul(height_pct) / 100,
        area,
    )
}

/// A dialog's frame and content.
#[derive(Debug, Clone)]
pub struct Dialog<'a> {
    title: String,
    lines: Vec<Line<'a>>,
    theme: &'a Theme,
}

impl<'a> Dialog<'a> {
    /// A dialog titled `title` showing `lines`.
    pub fn new(title: impl Into<String>, lines: Vec<Line<'a>>, theme: &'a Theme) -> Self {
        Self {
            title: title.into(),
            lines,
            theme,
        }
    }
}

impl Widget for Dialog<'_> {
    /// Clears `area` and draws the dialog over all of it: give it the rectangle from
    /// [`centered`] or [`centered_percent`].
    fn render(self, area: Rect, buf: &mut Buffer) {
        Clear.render(area, buf);
        Paragraph::new(self.lines)
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(self.theme.block_style())
                    .title(self.title),
            )
            .render(area, buf);
    }
}
