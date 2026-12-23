use crate::tile::Tile;

/// One grouped set in a hand path (sequence, triplet, pair, or open meld).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathGroup {
    /// Its tiles.
    pub tiles: Vec<Tile>,
    /// Open meld on the table (chi / pon / kan).
    pub open: bool,
}

/// Concrete hand shape for a recommendation row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathDecomposition {
    /// The groups.
    pub groups: Vec<PathGroup>,
    /// Tile(s) that complete this path from the current visible hand.
    pub missing: Vec<Tile>,
    /// Discard that reaches tenpai (1-shanten rows only).
    pub suggested_discard: Option<Tile>,
}

impl PathDecomposition {
    /// No groups, nothing missing.
    pub const fn empty() -> Self {
        Self {
            groups: Vec::new(),
            missing: Vec::new(),
            suggested_discard: None,
        }
    }
}
