//! More lines than fit: a dialog showing the window of them from a scroll offset, and the
//! offset that keeps a list's cursor in view.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Widget;

use crate::molecules::dialog::Dialog;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// The furthest offset that still fills `visible` rows with `total` lines.
pub fn max_offset(total: usize, visible: usize) -> usize {
    total.saturating_sub(visible)
}

/// The offset that shows line `cursor` of `total` in `visible` rows, in their middle where
/// the ends of the list allow it.
pub fn offset_showing(cursor: usize, total: usize, visible: usize) -> usize {
    cursor
        .saturating_sub(visible / 2)
        .min(max_offset(total, visible))
}

/// A scrolled dialog.
#[derive(Debug, Clone)]
pub struct ScrollView<'a> {
    title: String,
    lines: Vec<Line<'a>>,
    offset: usize,
    footer: Option<Line<'a>>,
    theme: &'a Theme,
}

impl<'a> ScrollView<'a> {
    /// `lines` in a dialog titled `title`, from line `offset`.
    pub fn new(
        title: impl Into<String>,
        lines: Vec<Line<'a>>,
        offset: usize,
        theme: &'a Theme,
    ) -> Self {
        Self {
            title: title.into(),
            lines,
            offset,
            footer: None,
            theme,
        }
    }

    /// With `footer` (its key hints) on the last row.
    #[must_use]
    pub fn footer(mut self, footer: Line<'a>) -> Self {
        self.footer = Some(footer);
        self
    }
}

impl Widget for ScrollView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let footer = usize::from(self.footer.is_some());
        let visible = usize::from(area.height.saturating_sub(2)).saturating_sub(footer);
        let offset = self.offset.min(max_offset(self.lines.len(), visible));
        let lines = self.lines.into_iter().skip(offset).take(visible).collect();
        let mut dialog = Dialog::new(self.title, lines, self.theme);
        if let Some(footer) = self.footer {
            dialog = dialog.footer(footer);
        }
        dialog.render(area, buf);
    }
}
