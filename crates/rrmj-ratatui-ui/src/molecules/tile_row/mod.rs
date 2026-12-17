//! A row of [`TileFace`] atoms after an optional label, with a separator between tiles:
//! `""` runs them together (`1m2m5prE`), `" "` spaces them (`1m 2m 5pr E`).

use ratatui::text::{Line, Span};

use crate::atoms::tile::TileFace;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// The tiles as one line, with `prefix` (a label such as `Hand `) before them and
/// `separator` between them.
pub fn line(
    prefix: Option<Span<'static>>,
    tiles: &[TileFace],
    separator: &'static str,
    theme: &Theme,
) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = prefix.into_iter().collect();
    for (i, tile) in tiles.iter().enumerate() {
        if i > 0 && !separator.is_empty() {
            spans.push(Span::raw(separator));
        }
        spans.push(tile.span(theme));
    }
    Line::from(spans)
}
