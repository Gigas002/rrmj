//! Draws the final scores from their [`MatchOverVm`]: a dialog over the table.

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::MatchOverVm;
use crate::widgets::form_dialog;

#[cfg(test)]
mod tests;

/// Draws `vm` in the middle of the frame.
pub fn draw(vm: &MatchOverVm, theme: &Theme, frame: &mut Frame) {
    form_dialog::render(&vm.dialog, theme, frame, frame.area());
}
