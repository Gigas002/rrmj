//! One seat at the table: its name, score and riichi, its melds, its river, and its hand
//! (the tiles for the seat shown, a count for the others). The border marks whose turn it
//! is.
//!
//! ```text
//! ┌ South (Right) · dealer ─┐    ┌ South (Right) · dealer ─┐
//! │ South (Right)   25000   │    │ 1m 9s S                 │
//! │                         │    │ [5p 5p 5p]              │
//! │ pon: 5p 5p 5p           │    └ 25000 RIICHI ───────────┘
//! │                         │
//! │ River                   │
//! │ 1m 9s S                 │
//! │ Hand (10 concealed)     │
//! └─────────────────────────┘
//! ```
//!
//! With room for everything it is drawn as on the left. Without, as on the right: the
//! score moves into the frame, labels and empty lines go, and the river gives up its
//! oldest rows. The shown seat's own hand sits at the bottom and is the last thing to go.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use rrmj_i18n::t;
use rrmj_ratatui_ui::atoms::badge::Badge;
use rrmj_ratatui_ui::atoms::tile::TileFace;
use rrmj_ratatui_ui::molecules::{flow, tile_row};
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
    /// Whether it can't ron; told of the seat shown alone.
    pub furiten: bool,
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

/// The score and the badges: riichi, furiten.
fn standing(props: &Props, theme: &Theme) -> Vec<Span<'static>> {
    let mut spans = vec![Span::raw(props.score.to_string())];
    if props.riichi {
        spans.push(Badge::new(t!("table-riichi"), Tone::Riichi).span(theme));
    }
    if props.furiten {
        spans.push(Badge::new(t!("table-furiten"), Tone::Danger).span(theme));
    }
    spans
}

/// Everything but the own hand, with labels and air, `width` cells wide.
fn roomy(props: &Props, theme: &Theme, width: usize) -> Vec<Line<'static>> {
    let name = if props.active {
        theme.actor_style(false)
    } else {
        theme.text_style()
    };
    let mut header = vec![Span::styled(props.name.clone(), name), Span::raw("   ")];
    header.extend(standing(props, theme));
    let mut lines = vec![Line::from(header), Line::from("")];
    for (kind, tiles) in &props.melds {
        let prefix = Span::styled(
            format!("{} ", t!("table-meld", kind = kind)),
            theme.text_style(),
        );
        lines.push(tile_row::line(Some(prefix), tiles, theme));
    }
    if !props.melds.is_empty() {
        lines.push(Line::from(""));
    }
    if !props.river.is_empty() {
        lines.push(Line::from(Span::styled(
            t!("table-river"),
            theme.muted_style(),
        )));
        lines.extend(tile_row::wrapped(&props.river, width, theme));
        lines.push(Line::from(""));
    }
    match props.hand {
        Hand::Own(_) => lines.push(Line::from(Span::styled(
            t!("table-hand"),
            theme.title_style(),
        ))),
        Hand::Hidden(0) => {}
        Hand::Hidden(count) => lines.push(Line::from(Span::styled(
            t!("table-hand-hidden", count = count),
            theme.muted_style(),
        ))),
    }
    lines
}

/// The river and the melds alone, in at most `rows` rows: the river's newest.
fn compact(props: &Props, theme: &Theme, width: usize, rows: usize) -> Vec<Line<'static>> {
    let melds = props.melds.iter().map(|(_, tiles)| {
        let mut meld = tile_row::line(Some(Span::raw("[")), tiles, theme);
        meld.push_span("]");
        meld
    });
    let mut melds = flow::lines(melds.collect(), " ", width);
    melds.truncate(rows);
    let mut lines = tile_row::wrapped(&props.river, width, theme);
    lines.drain(..lines.len().saturating_sub(rows - melds.len()));
    lines.extend(melds);
    lines
}

/// `spans` with a space on either side, off the frame's line.
fn framed(mut spans: Vec<Span<'static>>) -> Line<'static> {
    spans.insert(0, Span::raw(" "));
    spans.push(Span::raw(" "));
    Line::from(spans)
}

/// What the panel says in `width` by `height` cells.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Content {
    /// From the top.
    lines: Vec<Line<'static>>,
    /// At the bottom: the own hand.
    hand: Vec<Line<'static>>,
    /// In the frame, when the lines leave it out: the score and the badges.
    standing: Option<Line<'static>>,
}

fn content(props: &Props, theme: &Theme, width: usize, height: usize) -> Content {
    let mut hand = match &props.hand {
        Hand::Own(tiles) => tile_row::wrapped(tiles, width, theme),
        Hand::Hidden(_) => Vec::new(),
    };
    hand.truncate(height);
    let rows = height - hand.len();
    let lines = roomy(props, theme, width);
    if lines.len() <= rows {
        return Content {
            lines,
            hand,
            standing: None,
        };
    }
    Content {
        lines: compact(props, theme, width, rows),
        hand,
        standing: Some(framed(standing(props, theme))),
    }
}

/// Draws the panel over `area`; without room for a frame, only what is in it.
pub fn render(props: &Props, theme: &Theme, frame: &mut Frame, area: Rect) {
    let border = if props.active {
        theme.actor_style(false)
    } else {
        theme.block_style()
    };
    let title = if props.dealer {
        t!("table-dealer", seat = props.name)
    } else {
        props.name.clone()
    };
    let mut block = Block::default();
    if area.height > 2 {
        block = block
            .borders(Borders::ALL)
            .border_style(border)
            .title(title);
    }
    let inner = block.inner(area);
    let content = content(
        props,
        theme,
        usize::from(inner.width),
        usize::from(inner.height),
    );
    if let Some(standing) = content.standing
        && area.height > 2
    {
        block = block.title_bottom(standing.alignment(props.align));
    }
    frame.render_widget(block, area);
    let [body, hand] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(u16::try_from(content.hand.len()).unwrap_or(u16::MAX)),
    ])
    .areas(inner);
    frame.render_widget(Paragraph::new(content.lines).alignment(props.align), body);
    frame.render_widget(Paragraph::new(content.hand).alignment(props.align), hand);
}
