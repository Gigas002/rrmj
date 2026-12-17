//! Draws a list of recordings from its [`RecordingsVm`]: the menu frame over the whole
//! terminal.

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::RecordingsVm;
use crate::widgets::menu_frame;

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame.
pub fn draw(vm: &RecordingsVm, theme: &Theme, frame: &mut Frame) {
    menu_frame::render(&vm.frame, theme, frame, frame.area());
}
