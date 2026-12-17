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
    /// Ura-dora han.
    pub ura_dora: u8,
    /// Red-five han.
    pub aka_dora: u8,
    /// The points the winner would gain.
    pub expected_points: i32,
    /// Tsumo or ron.
    pub win_type: WinType,
    /// Grouped hand shape, missing tiles, and optional 1-shanten discard.
    pub decomposition: PathDecomposition,
}

impl Recommendation {
    /// `Complete`, `Tenpai (N waits)`, or `N-shanten`.
    pub fn shanten_label(&self) -> String {
        match self.shanten {
            -1 => "Complete".into(),
            0 => format!("Tenpai ({} waits)", self.wait_count),
            1 => "1-shanten".into(),
            n => format!("{n}-shanten"),
        }
    }

    /// `Tsumo`, or `Ron (seat N)` counting seats from 1.
    pub fn win_type_label(&self) -> String {
        match self.win_type {
            WinType::Tsumo => "Tsumo".into(),
            WinType::Ron { from } => format!("Ron (seat {})", from + 1),
        }
    }

    /// Its yaku, han, fu and points on one line.
    pub fn summary_line(&self) -> String {
        let yaku = self
            .yaku
            .iter()
            .map(|y| y.label())
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{} — {} han / {} fu — +{}",
            yaku, self.han, self.fu, self.expected_points
        )
    }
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
