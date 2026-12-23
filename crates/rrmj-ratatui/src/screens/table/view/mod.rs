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

/// The heights of the action bar and the status line in `height` rows; the playfield has
/// the rest, more of it on a short terminal, and all of a tiny one.
fn heights(height: u16) -> (u16, u16) {
    match height {
        0..8 => (0, 0),
        8..16 => (3, 1),
        16..30 => (5, 1),
        _ => (6, 3),
    }
}

/// Draws `vm` over the whole frame.
pub fn draw(vm: &TableVm, theme: &Theme, frame: &mut Frame) {
    let (actions, status) = heights(frame.area().height);
    let [board, actions, status] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(actions),
        Constraint::Length(status),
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
