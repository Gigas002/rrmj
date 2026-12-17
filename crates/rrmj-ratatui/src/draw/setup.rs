use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use crate::app::{App, NewGameSetup, SetupField};
use rrmj_core::agent::PlayerSlot;
use rrmj_ratatui_ui::tokens::theme::Theme;

pub fn draw_setup_popup(frame: &mut ratatui::Frame, area: Rect, app: &App, theme: &Theme) {
    let Some(setup) = app.setup() else {
        return;
    };
    let popup = crate::draw::open_popup(frame, area, 80, 78);
    draw_setup_content(frame, popup, setup, theme);
}

fn draw_setup_content(
    frame: &mut ratatui::Frame,
    area: Rect,
    screen: &NewGameSetup,
    theme: &Theme,
) {
    let setup = &screen.match_setup;
    let mut lines = Vec::new();
    lines.push(Line::from("Configure seats, then confirm."));
    lines.push(Line::from(""));

    for seat in 0..4 {
        let slot = setup.slots[seat];
        let slot_label = match slot {
            PlayerSlot::Human => "Human",
            PlayerSlot::Cpu => "CPU",
            PlayerSlot::Remote => "Remote",
        };
        let diff = rrmj_app::text::difficulty_label(setup.difficulties[seat]);
        let selected_type = matches!(screen.selected, SetupField::SeatType(s) if s == seat);
        let selected_diff = matches!(screen.selected, SetupField::SeatDifficulty(s) if s == seat);
        let type_style = if selected_type {
            theme.menu_selected_style()
        } else {
            Style::default().fg(theme.primary)
        };
        let diff_style = if selected_diff {
            theme.menu_selected_style()
        } else {
            Style::default().fg(theme.primary)
        };
        lines.push(Line::from(vec![
            Span::raw(format!("{}: ", rrmj_app::text::seat_name(seat))),
            Span::styled(format!("[{slot_label}]"), type_style),
            Span::raw("  "),
            Span::styled(format!("({diff})"), diff_style),
        ]));
    }

    lines.push(Line::from(""));
    let human_style = if screen.selected == SetupField::HumanSeat {
        theme.menu_selected_style()
    } else {
        Style::default().fg(theme.primary)
    };
    lines.push(Line::from(vec![
        Span::raw("Your seat: "),
        Span::styled(
            rrmj_app::text::seat_name(setup.human_seat).to_string(),
            human_style,
        ),
    ]));

    let cpu_style = if screen.selected == SetupField::CpuStepDelay {
        theme.menu_selected_style()
    } else {
        Style::default().fg(theme.primary)
    };
    lines.push(Line::from(vec![
        Span::raw("CPU decision delay: "),
        Span::styled(
            rrmj_app::text::label_cpu(setup.timers.cpu_step_delay_ms),
            cpu_style,
        ),
    ]));

    let turn_style = if screen.selected == SetupField::TurnTimer {
        theme.menu_selected_style()
    } else {
        Style::default().fg(theme.primary)
    };
    lines.push(Line::from(vec![
        Span::raw("Turn timer: "),
        Span::styled(
            rrmj_app::text::label_turn(setup.timers.turn_timer_ms),
            turn_style,
        ),
    ]));

    let response_style = if screen.selected == SetupField::ResponseTimer {
        theme.menu_selected_style()
    } else {
        Style::default().fg(theme.primary)
    };
    lines.push(Line::from(vec![
        Span::raw("Call response timer: "),
        Span::styled(
            rrmj_app::text::label_response(setup.timers.response_timer_ms),
            response_style,
        ),
    ]));

    let confirm_style = if screen.selected == SetupField::Confirm {
        theme.status_style().add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.primary)
    };
    lines.push(Line::from(Span::styled("> Start match", confirm_style)));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "↑/↓ navigate  space toggle  tab cycle  enter start  esc back",
        Style::default().fg(theme.muted),
    )));

    let body = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(theme.block_style())
            .title("New game setup"),
    );
    frame.render_widget(body, area);
}
