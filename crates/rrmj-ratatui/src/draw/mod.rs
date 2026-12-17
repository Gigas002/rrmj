mod help;
mod replay_review;
mod rules;
mod rules_content;
pub use rules::rules_line_count;

use ratatui::Frame;

use crate::app::{App, Screen};
use rrmj_ratatui_ui::tokens::theme::Theme;

pub fn draw(frame: &mut Frame, app: &App, theme: &Theme) {
    let area = frame.area();
    match app.screen() {
        Screen::MainMenu => draw_main_menu_screen(frame, app, theme),
        Screen::Table => draw_table_screen(frame, app, theme),
        Screen::ReplayReview => replay_review::draw_replay_review(frame, area, app, theme),
    }

    if app.help_open() {
        help::draw_help_popup(frame, area, app, theme);
    }
    if app.rules_open() {
        rules::draw_rules_popup(frame, area, app, theme);
    }
}

fn draw_main_menu_screen(frame: &mut Frame, app: &App, theme: &Theme) {
    app.draw_menu(frame, theme);
    app.draw_dialog(frame, theme);
}

fn draw_table_screen(frame: &mut Frame, app: &App, theme: &Theme) {
    app.draw_table(frame, theme);
    app.draw_overlay(frame, theme);
}

/// Clears a dialog's area, `width_pct` × `height_pct` of `area` in its middle, and returns
/// it.
pub fn open_popup(
    frame: &mut ratatui::Frame,
    area: ratatui::layout::Rect,
    width_pct: u16,
    height_pct: u16,
) -> ratatui::layout::Rect {
    let popup = rrmj_ratatui_ui::molecules::dialog::centered_percent(width_pct, height_pct, area);
    frame.render_widget(ratatui::widgets::Clear, popup);
    popup
}
