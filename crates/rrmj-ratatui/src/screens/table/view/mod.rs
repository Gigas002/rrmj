//! Draws the table from its [`TableVm`]: the playfield, the action bar under it, the
//! status line at the bottom.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::TableVm;
use crate::widgets::{action_bar, playfield};

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame.
pub fn draw(vm: &TableVm, theme: &Theme, frame: &mut Frame) {
    let [board, actions, status] = Layout::vertical([
        Constraint::Min(14),
        Constraint::Length(6),
        Constraint::Length(3),
    ])
    .areas(frame.area());
    playfield::render(&vm.playfield, theme, frame, board);
    action_bar::render(&vm.actions, theme, frame, actions);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(vm.status.clone(), theme.status_style()),
            Span::raw("  "),
            Span::raw(vm.message.clone()),
        ])),
        status,
    );
}
