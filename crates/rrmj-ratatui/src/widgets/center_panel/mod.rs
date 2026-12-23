//! The middle of the table: the round, the phase, how much wall is left, the dora
//! indicators and the riichi sticks on the table.
//!
//! ```text
//! ┌ Table ─────────────────────┐
//! │      East 2 · honba 1      │
//! │          Discard           │
//! │                            │
//! │ Wall ██████████░░░░ 42/70  │
//! │        Dora 3m 7p          │
//! │ Riichi sticks ×1 (1000 each) │
//! │  Dead wall ░░░░░░░░░░░░░░  │
//! └────────────────────────────┘
//! ```

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use rrmj_app::text::hand_label;
use rrmj_core::agent::PlayerView;
use rrmj_core::state::HandPhase;
use rrmj_core::wall::LIVE_WALL_AFTER_DEAL;
use rrmj_i18n::t;
use rrmj_ratatui_ui::atoms::meter::Meter;
use rrmj_ratatui_ui::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// What the panel shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The hand and its honba: `East 2 · honba 1`.
    pub round: String,
    /// The hand's phase: `Discard`.
    pub phase: String,
    /// Tiles left in the live wall.
    pub live_remaining: usize,
    /// The dora indicators' labels.
    pub dora: Vec<String>,
    /// Riichi sticks on the table.
    pub riichi_sticks: u8,
}

/// The phase as the table names it.
pub fn phase_label(phase: HandPhase) -> &'static str {
    match phase {
        HandPhase::Draw => t!("phase-draw"),
        HandPhase::Discard => t!("phase-discard"),
        HandPhase::Reaction => t!("phase-reaction"),
        HandPhase::Ended => t!("phase-ended"),
    }
}

/// The panel for `view`, with `live_remaining` tiles in the wall.
pub fn props(view: &PlayerView, live_remaining: usize) -> Props {
    Props {
        round: t!(
            "table-round",
            hand = hand_label(view.round_wind, view.kyoku),
            honba = view.honba
        ),
        phase: phase_label(view.phase).into(),
        live_remaining,
        dora: view
            .dora_indicators
            .iter()
            .map(ToString::to_string)
            .collect(),
        riichi_sticks: view.table_riichi_sticks,
    }
}

/// The wall bar's width, given room for its label and count beside it.
fn meter_width(width: usize) -> usize {
    let beside = Span::raw(t!("table-wall")).width() + "  70".len();
    width.saturating_sub(beside).min(20)
}

/// The panel's lines in `width` by `height` cells. Without room for all, the phase joins
/// the round and what only decorates goes.
pub fn lines(props: &Props, theme: &Theme, width: usize, height: usize) -> Vec<Line<'static>> {
    let round = Span::styled(props.round.clone(), theme.title_style());
    let phase = Span::styled(props.phase.clone(), theme.status_style());
    let facts = 1 + usize::from(!props.dora.is_empty()) + usize::from(props.riichi_sticks > 0);
    let roomy = height >= facts + 4;
    let mut lines = if roomy {
        vec![Line::from(round), Line::from(phase), Line::from("")]
    } else if height >= facts + 2 {
        vec![Line::from(round), Line::from(phase)]
    } else {
        vec![Line::from(vec![round, Span::raw(" · "), phase])]
    };
    lines.push(
        Meter::new(
            t!("table-wall"),
            props.live_remaining,
            LIVE_WALL_AFTER_DEAL,
            meter_width(width),
        )
        .line(theme),
    );
    if !props.dora.is_empty() {
        lines.push(Line::from(vec![
            Span::styled(format!("{} ", t!("table-dora")), theme.dora_style()),
            Span::styled(props.dora.join(" "), theme.text_style()),
        ]));
    }
    if props.riichi_sticks > 0 {
        lines.push(Line::from(Span::styled(
            t!("table-sticks", count = props.riichi_sticks),
            theme.riichi_style(false),
        )));
    }
    if roomy {
        lines.push(Line::from(Span::styled(
            format!("{} ░░░░░░░░░░░░░░", t!("table-dead-wall")),
            theme.muted_style(),
        )));
    }
    lines
}

/// Draws the panel over `area`.
pub fn render(props: &Props, theme: &Theme, frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme.block_style())
        .title(t!("table-title"));
    let inner = block.inner(area);
    let lines = lines(
        props,
        theme,
        usize::from(inner.width),
        usize::from(inner.height),
    );
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .block(block),
        area,
    );
}
