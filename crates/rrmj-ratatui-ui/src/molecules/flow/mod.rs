//! Pieces laid out one after the other, starting a new line when the next one doesn't fit:
//! the actions of a turn, a river of tiles. A piece is never split.
//!
//! ```text
//! Ron (r)  Pon (o)  Chi (c)
//! Pass (p)
//! ```

use ratatui::text::{Line, Span};

#[cfg(test)]
mod tests;

/// `pieces` on lines at most `width` cells wide, `gap` between two on the same line. A
/// piece wider than that has a line of its own.
pub fn lines(pieces: Vec<Line<'static>>, gap: &'static str, width: usize) -> Vec<Line<'static>> {
    let gap_width = Span::raw(gap).width();
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut used = 0;
    for piece in pieces {
        let needed = piece.width();
        match lines.last_mut() {
            Some(line) if used + gap_width + needed <= width => {
                if !gap.is_empty() {
                    line.spans.push(Span::raw(gap));
                }
                line.spans.extend(piece.spans);
                used += gap_width + needed;
            }
            _ => {
                lines.push(Line::from(piece.spans));
                used = needed;
            }
        }
    }
    lines
}
