//! Draws the replay from its [`ReplayVm`]: the board in a frame, the status line, then
//! the info panel beside the event log.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::{InfoLine, ReplayVm};
use crate::widgets::playfield;

#[cfg(test)]
mod tests;

fn panel<'a>(title: impl Into<Line<'a>>, theme: &Theme) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(theme.block_style())
        .title(title)
}

fn draw_info(vm: &ReplayVm, theme: &Theme, frame: &mut Frame, area: Rect) {
    let lines: Vec<Line> = vm
        .info
        .iter()
        .map(|line| match line {
            InfoLine::Title(text) => Line::from(Span::styled(text.clone(), theme.status_style())),
            InfoLine::Text(text) => Line::from(text.clone()),
            InfoLine::Blank => Line::from(""),
        })
        .collect();
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(panel("Replay info", theme)),
        area,
    );
}

fn draw_log(vm: &ReplayVm, theme: &Theme, frame: &mut Frame, area: Rect) {
    let height = usize::from(area.height.saturating_sub(2));
    let lines: Vec<Line> = vm
        .log
        .iter()
        .skip(vm.scroll)
        .take(height)
        .map(|line| {
            let style = if line.current {
                theme.menu_selected_style().add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.primary)
            };
            Line::from(Span::styled(line.text.clone(), style))
        })
        .collect();
    frame.render_widget(
        Paragraph::new(lines).block(panel(vm.log_title.clone(), theme)),
        area,
    );
}

/// Draws `vm` over the whole frame.
pub fn draw(vm: &ReplayVm, theme: &Theme, frame: &mut Frame) {
    let [board, status, bottom] = Layout::vertical([
        Constraint::Min(14),
        Constraint::Length(3),
        Constraint::Min(8),
    ])
    .areas(frame.area());
    let block = panel("Replay", theme);
    let inner = block.inner(board);
    frame.render_widget(block, board);
    playfield::render(&vm.playfield, theme, frame, inner);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            vm.status.clone(),
            theme.status_style(),
        ))),
        status,
    );
    let [info, log] =
        Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)]).areas(bottom);
    draw_info(vm, theme, frame, info);
    draw_log(vm, theme, frame, log);
}
