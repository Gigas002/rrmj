//! Draws the path prompt from its [`PathPromptVm`]: a dialog over the screen behind.

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::PathPromptVm;
use crate::widgets::form_dialog;

#[cfg(test)]
mod tests;

/// Draws `vm` in the middle of the frame.
pub fn draw(vm: &PathPromptVm, theme: &Theme, frame: &mut Frame) {
    form_dialog::render(&vm.dialog, theme, frame, frame.area());
}
