//! A row of [`TileFace`] atoms after an optional label, spaced so the `r` of a red five
//! belongs to its tile (`Hand 1m 2m 5pr E`); on one line, or on as many as a width needs.

use ratatui::text::{Line, Span};

use crate::atoms::tile::TileFace;
use crate::molecules::flow;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// Between two tiles.
const GAP: &str = " ";

/// The tiles as one line, with `prefix` (a label such as `Hand `) before them.
pub fn line(prefix: Option<Span<'static>>, tiles: &[TileFace], theme: &Theme) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = prefix.into_iter().collect();
    for (i, tile) in tiles.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(GAP));
        }
        spans.push(tile.span(theme));
    }
    Line::from(spans)
}

/// The tiles on lines at most `width` cells wide.
pub fn wrapped(tiles: &[TileFace], width: usize, theme: &Theme) -> Vec<Line<'static>> {
    let tiles = tiles.iter().map(|tile| Line::from(tile.span(theme)));
    flow::lines(tiles.collect(), GAP, width)
}
