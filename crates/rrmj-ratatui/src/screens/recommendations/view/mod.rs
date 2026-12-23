//! Draws the ways to win from their [`RecommendationsVm`]: a dialog over the table, from
//! the scrolled-to line as far as it fits.

use ratatui::Frame;
use ratatui::text::{Line, Span};
use rrmj_i18n::t;
use rrmj_ratatui_ui::molecules::dialog::centered_percent;
use rrmj_ratatui_ui::molecules::hints::Hints;
use rrmj_ratatui_ui::molecules::scroll_view::ScrollView;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::{RecLine, RecommendationsVm};

#[cfg(test)]
mod tests;

fn line(line: &RecLine, theme: &Theme) -> Line<'static> {
    match line {
        RecLine::Title(text) => Line::from(Span::styled(text.clone(), theme.title_style())),
        RecLine::Heading(text) => Line::from(Span::styled(text.clone(), theme.status_style())),
        RecLine::Text(text) => Line::from(text.clone()),
        RecLine::Hint(text) => Line::from(Span::styled(text.clone(), theme.muted_style())),
        RecLine::Blank => Line::from(""),
    }
}

/// Draws `vm` in the middle of the frame.
pub fn draw(vm: &RecommendationsVm, theme: &Theme, frame: &mut Frame) {
    let area = centered_percent(80, 70, frame.area());
    let width = usize::from(area.width.saturating_sub(2));
    let lines: Vec<Line> = vm.lines.iter().map(|l| line(l, theme)).collect();
    let list = ScrollView::new(t!("recommendations-title"), lines, vm.scroll, theme)
        .footer(Hints::new(&vm.hints, theme).line(Some(width)));
    frame.render_widget(list, area);
}
