#[cfg(test)]
mod tests;

mod decomposition;

use crate::scoring::{WinType, Yaku};
use crate::tile::Tile;

pub use decomposition::{PathDecomposition, PathGroup};

/// One scored path toward a winning hand for planning UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recommendation {
    /// −1 = winning hand now, 0 = tenpai, 1+ = tiles away from tenpai.
    pub shanten: i8,
    /// Distinct tiles that complete this path (0 when already complete).
    pub wait_count: usize,
    /// Representative completing tile when applicable.
    pub win_tile: Option<Tile>,
    /// The yaku it would score.
    pub yaku: Vec<Yaku>,
    /// Total han, dora included.
    pub han: u8,
    /// Fu.
    pub fu: u8,
    /// Dora han.
    pub dora: u8,
    /// Red-five han.
    pub aka_dora: u8,
    /// The points the winner would gain.
    pub expected_points: i32,
    /// Tsumo or ron.
    pub win_type: WinType,
    /// Grouped hand shape, missing tiles, and optional 1-shanten discard.
    pub decomposition: PathDecomposition,
}

/// Sort by expected score, then closeness (shanten, wait count).
pub fn sort_recommendations(paths: &mut [Recommendation]) {
    paths.sort_by(|a, b| {
        b.expected_points
            .cmp(&a.expected_points)
            .then_with(|| a.shanten.cmp(&b.shanten))
            .then_with(|| a.wait_count.cmp(&b.wait_count))
    });
}
