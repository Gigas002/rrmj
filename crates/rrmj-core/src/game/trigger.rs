use crate::tile::Tile;

/// When to evaluate abortive-draw rules after a state change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbortiveTrigger {
    /// The deal: a starting hand may abort (nine terminals).
    FirstTurn,
    /// A seat's first discard (four winds).
    FirstDiscard {
        /// The seat.
        seat: usize,
        /// The tile.
        tile: Tile,
    },
    /// A kan (four kans).
    KanDeclared,
    /// A riichi (four riichi).
    RiichiDeclared,
}
