//! A dialog: a bordered, titled box centred over what is behind it, which it clears, with
//! wrapped lines inside and an optional footer (its key hints). It grows to its content;
//! what still doesn't fit scrolls to the line in focus, and the footer always shows.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Widget, Wrap};

use crate::molecules::scroll_view::offset_showing;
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

/// The rows `line` takes wrapped at words to `width` cells, its indent kept.
fn rows(line: &Line, width: usize) -> usize {
    let width = width.max(1);
    let text = line.to_string();
    let indent = text.len() - text.trim_start().len();
    let (mut rows, mut used, mut gap) = (1, indent, 0);
    for word in text.split_whitespace() {
        let word = Span::raw(word).width();
        if used + gap + word <= width {
            used += gap + word;
        } else {
            if used > 0 {
                rows += 1;
            }
            // A word wider than the dialog is broken over rows of its own.
            let broken = word.saturating_sub(1) / width;
            rows += broken;
            used = word - broken * width;
        }
        gap = 1;
    }
    rows
}

fn cells(count: usize) -> u16 {
    u16::try_from(count).unwrap_or(u16::MAX)
}

/// A dialog's frame and content.
#[derive(Debug, Clone)]
pub struct Dialog<'a> {
    title: String,
    lines: Vec<Line<'a>>,
    footer: Option<Line<'a>>,
    focus: usize,
    theme: &'a Theme,
}

impl<'a> Dialog<'a> {
    /// A dialog titled `title` showing `lines`.
    pub fn new(title: impl Into<String>, lines: Vec<Line<'a>>, theme: &'a Theme) -> Self {
        Self {
            title: title.into(),
            lines,
            footer: None,
            focus: 0,
            theme,
        }
    }

    /// With `footer` under the lines, an empty row between them where there is room.
    #[must_use]
    pub fn footer(mut self, footer: Line<'a>) -> Self {
        self.footer = Some(footer);
        self
    }

    /// With line `index` in view, however few rows there are.
    #[must_use]
    pub fn focus(mut self, index: usize) -> Self {
        self.focus = index;
        self
    }

    /// The rectangle to draw the dialog in, in the middle of `area`: the given percentages
    /// of it, or what the content needs if that is more.
    pub fn area(&self, width_pct: u16, height_pct: u16, area: Rect) -> Rect {
        let share = centered_percent(width_pct, height_pct, area);
        let widest = self.lines.iter().chain(&self.footer).map(Line::width).max();
        let width = cells(widest.unwrap_or(0))
            .saturating_add(2)
            .clamp(share.width, area.width.max(share.width));
        let inner = usize::from(width.saturating_sub(2));
        let body: usize = self.lines.iter().map(|line| rows(line, inner)).sum();
        let footer = if self.footer.is_some() { 2 } else { 0 };
        let height = cells(body + footer).saturating_add(2).max(share.height);
        centered(width, height, area)
    }
}

impl Widget for Dialog<'_> {
    /// Clears `area` and draws the dialog over all of it: give it the rectangle from
    /// [`Dialog::area`].
    fn render(self, area: Rect, buf: &mut Buffer) {
        Clear.render(area, buf);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(self.theme.block_style())
            .title(self.title);
        let inner = block.inner(area);
        block.render(area, buf);
        let width = usize::from(inner.width);
        let heights: Vec<usize> = self.lines.iter().map(|line| rows(line, width)).collect();
        let total = cells(heights.iter().sum());
        let body = match self.footer {
            None => inner,
            Some(footer) => {
                let below = inner.height.saturating_sub(total.saturating_add(2));
                let [body, footer_row, _] = Layout::vertical([
                    Constraint::Fill(1),
                    Constraint::Length(1),
                    Constraint::Length(below),
                ])
                .areas(inner);
                footer.render(footer_row, buf);
                body
            }
        };
        let focus = heights.iter().take(self.focus).sum();
        let offset = offset_showing(focus, usize::from(total), usize::from(body.height));
        Paragraph::new(self.lines)
            .wrap(Wrap { trim: false })
            .scroll((cells(offset), 0))
            .render(body, buf);
    }
}
