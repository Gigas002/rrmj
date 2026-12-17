//! Draws the help from its [`HelpVm`]: a dialog over the screen.

use ratatui::Frame;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use rrmj_ratatui_ui::molecules::dialog::{Dialog, centered_percent};
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::{HelpLine, HelpVm};

#[cfg(test)]
mod tests;

/// Draws `vm` in the middle of the frame.
pub fn draw(vm: &HelpVm, theme: &Theme, frame: &mut Frame) {
    let lines: Vec<Line> = vm
        .lines
        .iter()
        .map(|line| match line {
            HelpLine::Text(text) => Line::from(text.clone()),
            HelpLine::Heading(text) => {
                Line::from(Span::styled(text.clone(), Style::default().fg(theme.muted)))
            }
            HelpLine::Blank => Line::from(""),
        })
        .collect();
    let area = centered_percent(85, 80, frame.area());
    frame.render_widget(Dialog::new("Help", lines, theme), area);
}
