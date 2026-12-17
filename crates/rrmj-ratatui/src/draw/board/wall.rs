use ratatui::style::Style;
use ratatui::text::{Line, Span};
use rrmj_core::tile::Tile;
use rrmj_core::wall::LIVE_WALL_AFTER_DEAL;

use rrmj_ratatui_ui::atoms::meter::Meter;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::draw::render::tile_label;

pub fn wall_lines(
    live_remaining: usize,
    dora: &[Tile],
    riichi_sticks: u8,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();

    lines.push(Meter::new("Wall", live_remaining, LIVE_WALL_AFTER_DEAL, 20).line(theme));

    if !dora.is_empty() {
        let labels: Vec<String> = dora.iter().map(|t| tile_label(*t)).collect();
        lines.push(Line::from(vec![
            Span::styled("Dora ", theme.dora_style()),
            Span::styled(labels.join(" "), Style::default().fg(theme.primary)),
        ]));
    }

    if riichi_sticks > 0 {
        lines.push(Line::from(Span::styled(
            format!("Riichi sticks ×{riichi_sticks} (1000 each)"),
            theme.riichi_style(false),
        )));
    }

    lines.push(Line::from(Span::styled(
        "Dead wall ░░░░░░░░░░░░░░",
        theme.muted_style(),
    )));

    lines
}
