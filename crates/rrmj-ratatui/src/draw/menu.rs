use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use crate::app::{App, SettingsField};
use crate::config::theme_names;
use rrmj_app::text::difficulty_label;
use rrmj_ratatui_ui::tokens::theme::Theme;

/// Centered settings dialog over the main menu.
pub fn draw_settings_popup(frame: &mut ratatui::Frame, area: Rect, app: &App, theme: &Theme) {
    let popup = crate::draw::open_popup(frame, area, 80, 75);
    draw_settings_content(frame, popup, app, theme);
}

fn draw_settings_content(frame: &mut ratatui::Frame, area: Rect, app: &App, theme: &Theme) {
    let cfg = app.settings();
    let field = app.settings_field();
    let theme_label = Theme::named(&cfg.theme).label;

    let row = |label: &str, value: &str, selected: bool| -> Line<'static> {
        let prefix = if selected { "> " } else { "  " };
        let style = if selected {
            theme.menu_selected_style()
        } else {
            Style::default().fg(theme.primary)
        };
        Line::from(Span::styled(format!("{prefix}{label}: {value}"), style))
    };

    let lines = vec![
        Line::from("Settings — changes saved when you press Esc"),
        Line::from(""),
        row("Theme", theme_label, field == SettingsField::Theme),
        row(
            "Rules profile",
            cfg.rules_profile.as_str(),
            field == SettingsField::RulesProfile,
        ),
        row(
            "Default CPU difficulty",
            difficulty_label(cfg.default_difficulty),
            field == SettingsField::DefaultDifficulty,
        ),
        row(
            "Preferred human seat",
            rrmj_app::text::seat_name(cfg.human_seat),
            field == SettingsField::HumanSeat,
        ),
        row(
            "CPU decision delay",
            &rrmj_app::text::label_cpu(cfg.cpu_step_delay_ms),
            field == SettingsField::CpuStepDelay,
        ),
        row(
            "Turn timer",
            &rrmj_app::text::label_turn(cfg.turn_timer_ms),
            field == SettingsField::TurnTimer,
        ),
        row(
            "Call response timer",
            &rrmj_app::text::label_response(cfg.response_timer_ms),
            field == SettingsField::ResponseTimer,
        ),
        Line::from(""),
        Line::from(match app.config_path() {
            Some(path) => format!("Config file: {}", path.display()),
            None => "Config file: none (--no-config): changes last until you quit".into(),
        }),
        Line::from(format!("Keybinds: {}", app.keybinds_path().display())),
        Line::from(format!("Built-in themes: {}", theme_names().join(", "))),
        Line::from(""),
        Line::from(Span::styled(
            "↑/↓ navigate  enter/space/tab change  esc save & back",
            Style::default().fg(theme.muted),
        )),
    ];

    let widget = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(theme.block_style())
            .title("Settings"),
    );
    frame.render_widget(widget, area);
}
