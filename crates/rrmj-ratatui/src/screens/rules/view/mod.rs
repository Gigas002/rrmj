//! Draws the cheatsheet from its [`RulesVm`]: nearly the whole frame, each line in its
//! kind's style and its section's tone.

use ratatui::Frame;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use rrmj_i18n::t;
use rrmj_ratatui_ui::molecules::dialog::centered_percent;
use rrmj_ratatui_ui::molecules::hints::Hints;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::content::{CheatLine, LineKind, SectionTone};
use super::view_model::RulesVm;

#[cfg(test)]
mod tests;

fn tone_style(tone: Option<SectionTone>, theme: &Theme) -> Style {
    let color = match tone {
        Some(SectionTone::Closed) => theme.danger,
        Some(SectionTone::Timing) => theme.riichi,
        Some(SectionTone::Pattern) => theme.safe,
        Some(SectionTone::Yakuman) => theme.dora,
        Some(SectionTone::Dora) => theme.logo,
        Some(SectionTone::Scoring) => theme.score,
        Some(SectionTone::Reference) => theme.border,
        None => theme.primary,
    };
    Style::default().fg(color)
}

fn line(line: &CheatLine, theme: &Theme) -> Line<'static> {
    if line.text.is_empty() {
        return Line::from("");
    }
    let base = tone_style(line.tone, theme);
    let style = match line.kind {
        LineKind::Legend | LineKind::Footer => Style::default().fg(theme.muted),
        LineKind::Title => theme
            .title_style()
            .add_modifier(Modifier::UNDERLINED | Modifier::BOLD),
        LineKind::Section => base.add_modifier(Modifier::BOLD),
        LineKind::Subsection => base.add_modifier(Modifier::BOLD | Modifier::ITALIC),
        LineKind::YakuHead => Style::default()
            .fg(theme.primary)
            .add_modifier(Modifier::BOLD),
        LineKind::Example => Style::default().fg(theme.accent),
        LineKind::Prose => Style::default().fg(theme.primary),
        LineKind::TableHead => base.add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        LineKind::TableRow => Style::default().fg(theme.score),
    };
    Line::from(Span::styled(line.text.clone(), style))
}

/// Draws `vm` over nearly the whole frame. Lines keep their leading spaces: the
/// examples and tables are indented.
pub fn draw(vm: &RulesVm, theme: &Theme, frame: &mut Frame) {
    let area = centered_percent(98, 96, frame.area());
    let visible: Vec<Line> = vm
        .lines
        .iter()
        .skip(vm.scroll)
        .take(usize::from(area.height.saturating_sub(2)))
        .map(|l| line(l, theme))
        .collect();
    let width = usize::from(area.width.saturating_sub(2));
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(visible).wrap(Wrap { trim: false }).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(theme.block_style())
                .title(t!("rules-title"))
                .title_bottom(Hints::new(&vm.hints, theme).line(Some(width))),
        ),
        area,
    );
}
