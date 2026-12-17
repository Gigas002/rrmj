//! One seat at the table: its name, score and riichi, its melds, its river, and its hand
//! (the tiles for the seat shown, a count for the others). The border marks whose turn it
//! is.
//!
//! ```text
//! ┌ South (Right) · dealer ─┐
//! │ South (Right)   25000 RIICHI │
//! │                         │
//! │ pon: 5p5p5p             │
//! │ River                   │
//! │ 1m9s3z                  │
//! │ Hand (10 concealed)     │
//! └─────────────────────────┘
//! ```

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use rrmj_ratatui_ui::atoms::badge::Badge;
use rrmj_ratatui_ui::atoms::tile::TileFace;
use rrmj_ratatui_ui::molecules::tile_row;
use rrmj_ratatui_ui::tokens::theme::Theme;
use rrmj_ratatui_ui::tokens::tone::Tone;

#[cfg(test)]
mod tests;

/// The seat's hand as shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hand {
    /// The seat shown: its tiles.
    Own(Vec<TileFace>),
    /// Another seat: how many tiles it hides (none: nothing is shown).
    Hidden(usize),
}

/// What the panel shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The seat's name: `South (Right)`.
    pub name: String,
    /// Whether it deals this hand.
    pub dealer: bool,
    /// Its score.
    pub score: i32,
    /// Whether it declared riichi.
    pub riichi: bool,
    /// Whether it is its turn.
    pub active: bool,
    /// Its melds: kind and tiles.
    pub melds: Vec<(String, Vec<TileFace>)>,
    /// Its discards, in order.
    pub river: Vec<TileFace>,
    /// Its hand.
    pub hand: Hand,
    /// Where its lines sit: the left seat to the left, and so on.
    pub align: Alignment,
}

/// The seat's name: its wind and where it sits from the seat shown.
pub fn seat_label(seat: usize, shown: usize) -> String {
    let wind = rrmj_app::text::seat_name(seat);
    let place = match (seat + 4 - shown % 4) % 4 {
        0 => "You",
        1 => "Right",
        2 => "Across",
        _ => "Left",
    };
    format!("{wind} ({place})")
}

/// The panel's lines.
pub fn lines(props: &Props, theme: &Theme) -> Vec<Line<'static>> {
    let name = if props.active {
        theme.actor_style(false)
    } else {
        theme.text_style()
    };
    let mut header = vec![
        Span::styled(props.name.clone(), name),
        Span::raw(format!("  {:>6}", props.score)),
    ];
    if props.riichi {
        header.push(Badge::new("RIICHI", Tone::Riichi).span(theme));
    }
    let mut lines = vec![Line::from(header), Line::from("")];
    for (kind, tiles) in &props.melds {
        let prefix = Span::styled(format!("{kind}: "), theme.text_style());
        lines.push(tile_row::line(Some(prefix), tiles, "", theme));
    }
    if !props.melds.is_empty() {
        lines.push(Line::from(""));
    }
    if !props.river.is_empty() {
        lines.push(Line::from(Span::styled("River", theme.muted_style())));
        lines.push(tile_row::line(None, &props.river, "", theme));
        lines.push(Line::from(""));
    }
    match &props.hand {
        Hand::Own(tiles) => {
            lines.push(Line::from(Span::styled("Hand", theme.title_style())));
            lines.push(tile_row::line(None, tiles, "", theme));
        }
        Hand::Hidden(0) => {}
        Hand::Hidden(count) => lines.push(Line::from(Span::styled(
            format!("Hand ({count} concealed)"),
            theme.muted_style(),
        ))),
    }
    lines
}

/// Draws the panel over `area`.
pub fn render(props: &Props, theme: &Theme, frame: &mut Frame, area: Rect) {
    let border = if props.active {
        theme.actor_style(false)
    } else {
        theme.block_style()
    };
    let title = if props.dealer {
        format!("{} · dealer", props.name)
    } else {
        props.name.clone()
    };
    frame.render_widget(
        Paragraph::new(lines(props, theme))
            .alignment(props.align)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(border)
                    .title(title),
            ),
        area,
    );
}
