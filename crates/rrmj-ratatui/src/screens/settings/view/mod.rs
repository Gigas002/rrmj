//! Draws the preferences from their [`SettingsVm`]: a dialog over the main menu.

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::SettingsVm;
use crate::widgets::form_dialog;

#[cfg(test)]
mod tests;

/// Draws `vm` in the middle of the frame.
pub fn draw(vm: &SettingsVm, theme: &Theme, frame: &mut Frame) {
    form_dialog::render(&vm.dialog, theme, frame, frame.area());
}
