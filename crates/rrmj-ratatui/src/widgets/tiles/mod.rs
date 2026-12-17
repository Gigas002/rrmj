//! The game's tiles as the design system's [`TileFace`] atoms: the label, red fives, and
//! the role a tile has on the table (selected, just drawn, the latest discard, a copy of
//! the tile in focus, dora). Rows of them are drawn by
//! [`rrmj_ratatui_ui::molecules::tile_row`].

use rrmj_core::hand::{KanForm, Meld, MeldKind};
use rrmj_core::rules::is_hand_dora;
use rrmj_core::tile::Tile;
use rrmj_ratatui_ui::atoms::tile::{Emphasis, TileFace};

#[cfg(test)]
mod tests;

/// What makes the tiles of a row stand out.
#[derive(Debug, Clone, Copy, Default)]
pub struct Marks<'a> {
    /// The tile under the cursor, by index in the row.
    pub selected: Option<usize>,
    /// The tile just drawn, by index in the row.
    pub drawn: Option<usize>,
    /// The latest discard, by index in the row.
    pub recent: Option<usize>,
    /// The tile in focus elsewhere: its copies here stand out (a red five matches a five).
    pub matching: Option<Tile>,
    /// The dora indicators: the dora stand out.
    pub dora_indicators: &'a [Tile],
    /// Whether red fives are dora.
    pub aka_dora: bool,
}

/// `tile` as a face, at index `index` of a row marked by `marks`.
pub fn face(tile: Tile, index: usize, marks: &Marks<'_>) -> TileFace {
    let matched = marks.matching.is_some_and(|m| m.matches_identity(tile));
    let dora = is_hand_dora(tile, marks.dora_indicators, marks.aka_dora);
    TileFace::new(tile.to_string(), tile.is_red()).emphasis(Emphasis::strongest(
        marks.selected == Some(index),
        marks.recent == Some(index),
        marks.drawn == Some(index),
        matched,
        dora,
    ))
}

/// `tiles` as faces, marked by `marks`.
pub fn row(tiles: &[Tile], marks: &Marks<'_>) -> Vec<TileFace> {
    tiles
        .iter()
        .enumerate()
        .map(|(i, tile)| face(*tile, i, marks))
        .collect()
}

/// The faces of tiles with no role: a chi to choose, for one.
pub fn plain(tiles: &[Tile]) -> Vec<TileFace> {
    row(tiles, &Marks::default())
}

/// A meld: its kind (`pon`, `minkan`) and its tiles, the dora standing out.
pub fn meld(meld: &Meld, dora_indicators: &[Tile], aka_dora: bool) -> (String, Vec<TileFace>) {
    let marks = Marks {
        dora_indicators,
        aka_dora,
        ..Marks::default()
    };
    (meld_kind(meld.kind()).into(), row(meld.tiles(), &marks))
}

/// A meld's kind as the table names it.
pub fn meld_kind(kind: MeldKind) -> &'static str {
    match kind {
        MeldKind::Chi => "chi",
        MeldKind::Pon => "pon",
        MeldKind::Kan(KanForm::Open) => "minkan",
        MeldKind::Kan(KanForm::Closed) => "ankan",
    }
}
