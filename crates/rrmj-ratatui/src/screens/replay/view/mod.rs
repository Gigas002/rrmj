//! Draws the replay from its [`ReplayVm`]: the board in a frame, the status line, then
//! the info panel beside the event log.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use rrmj_i18n::t;
use rrmj_ratatui_ui::molecules::scroll_view::{max_offset, offset_showing};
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
            .wrap(Wrap { trim: false })
            .block(panel(t!("replay-info-title"), theme)),
        area,
    );
}

fn draw_log(vm: &ReplayVm, theme: &Theme, frame: &mut Frame, area: Rect) {
    let height = usize::from(area.height.saturating_sub(2));
    let offset = vm.scroll.map_or_else(
        || offset_showing(vm.cursor, vm.log.len(), height),
        |scroll| scroll.min(max_offset(vm.log.len(), height)),
    );
    let lines: Vec<Line> = vm
        .log
        .iter()
        .skip(offset)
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

/// The rows from which on the board has a frame, and the panels under it air.
const ROOMY: u16 = 36;

/// Draws `vm` over the whole frame. On a short terminal the board comes first: it loses its
/// frame, and the panels keep a few rows, or none.
pub fn draw(vm: &ReplayVm, theme: &Theme, frame: &mut Frame) {
    let height = frame.area().height;
    let (rows, status_rows, panel_rows) = if height >= ROOMY {
        (Constraint::Min(14), 3, Constraint::Min(8))
    } else {
        let panels = if height < 16 { 0 } else { height / 5 };
        (
            Constraint::Fill(1),
            u16::from(height > 7),
            Constraint::Length(panels),
        )
    };
    let [board, status, bottom] =
        Layout::vertical([rows, Constraint::Length(status_rows), panel_rows]).areas(frame.area());
    let mut inner = board;
    if height >= ROOMY {
        let block = panel(t!("replay-title"), theme);
        inner = block.inner(board);
        frame.render_widget(block, board);
    }
    playfield::render(&vm.playfield, theme, frame, inner);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            vm.status.clone(),
            theme.status_style(),
        )))
        .wrap(Wrap { trim: true }),
        status,
    );
    let [info, log] =
        Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)]).areas(bottom);
    draw_info(vm, theme, frame, info);
    draw_log(vm, theme, frame, log);
}
