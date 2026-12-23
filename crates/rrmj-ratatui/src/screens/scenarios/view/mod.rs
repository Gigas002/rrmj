//! Draws a list of scenarios from its [`ScenariosVm`]: the menu frame over the whole
//! terminal.

use ratatui::Frame;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::ScenariosVm;
use crate::widgets::menu_frame;

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame.
pub fn draw(vm: &ScenariosVm, theme: &Theme, frame: &mut Frame) {
    menu_frame::render(&vm.frame, theme, frame, frame.area());
}
