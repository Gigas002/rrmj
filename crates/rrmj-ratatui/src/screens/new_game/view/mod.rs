//! Draws the new-game form from its [`NewGameVm`]: a dialog over the main menu.

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::NewGameVm;
use crate::widgets::form_dialog;

#[cfg(test)]
mod tests;

/// Draws `vm` in the middle of the frame.
pub fn draw(vm: &NewGameVm, theme: &Theme, frame: &mut Frame) {
    form_dialog::render(&vm.dialog, theme, frame, frame.area());
}
