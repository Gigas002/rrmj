//! Draws the seat picker from its [`ResumeVm`]: a dialog over the list it came from.

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::ResumeVm;
use crate::widgets::form_dialog;

#[cfg(test)]
mod tests;

/// Draws `vm` in the middle of the frame.
pub fn draw(vm: &ResumeVm, theme: &Theme, frame: &mut Frame) {
    form_dialog::render(&vm.dialog, theme, frame, frame.area());
}
