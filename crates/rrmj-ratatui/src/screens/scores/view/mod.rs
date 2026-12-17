//! Draws the standings from their [`ScoresVm`]: a dialog over the table, the human's seat
//! highlighted.

use ratatui::Frame;
use ratatui::text::{Line, Span};
use rrmj_ratatui_ui::molecules::dialog::{Dialog, centered_percent};
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::view_model::ScoresVm;

#[cfg(test)]
mod tests;

/// Draws `vm` in the middle of the frame.
pub fn draw(vm: &ScoresVm, theme: &Theme, frame: &mut Frame) {
    let mut lines = vec![
        Line::from(Span::styled(vm.header.clone(), theme.title_style())),
        Line::from(""),
    ];
    lines.extend(vm.standings.iter().map(|standing| {
        let name = if standing.you {
            theme.menu_selected_style()
        } else {
            theme.text_style()
        };
        Line::from(vec![
            Span::raw(format!("{}. ", standing.place)),
            Span::styled(standing.name.clone(), name),
            Span::raw(format!("  {:>6}", standing.score)),
        ])
    }));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        vm.footer.clone(),
        theme.muted_style(),
    )));
    let area = centered_percent(55, 45, frame.area());
    frame.render_widget(Dialog::new("Scores", lines, theme), area);
}
