//! [`Event`]: the match's log, one entry per thing that happened, in order; a
//! recording is its seed and these events.

use crate::game::{AbortiveDrawKind, RoundWind};
use crate::hand::MeldKind;
use crate::scoring::ScoringResult;
use crate::tile::Tile;

/// A state change that has been applied to the hand.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Event {
    /// Initial deal completed; dealer holds 14 tiles, others hold 13.
    Dealt {
        /// The dealer's seat.
        dealer: usize,
    },
    /// A seat drew a tile from the live wall.
    Drawn {
        /// The seat.
        seat: usize,
        /// The tile drawn.
        tile: Tile,
    },
    /// A seat discarded a tile to the river.
    Discarded {
        /// The seat.
        seat: usize,
        /// The tile discarded.
        tile: Tile,
    },
    /// A seat declared riichi with a discard.
    RiichiDeclared {
        /// The seat.
        seat: usize,
        /// The discard that declared it.
        discard: Tile,
    },
    /// A seat called the last discard.
    Called {
        /// The calling seat.
        seat: usize,
        /// The seat whose discard it called.
        from: usize,
        /// The meld it made.
        meld: MeldKind,
        /// The meld's tiles, the called one included.
        tiles: Vec<Tile>,
    },
    /// A new dora indicator was revealed after a kan.
    DoraRevealed {
        /// The indicator.
        tile: Tile,
    },
    /// A rinshan draw after a kan.
    RinshanDrawn {
        /// The seat.
        seat: usize,
        /// The replacement tile drawn.
        tile: Tile,
    },
    /// A seat upgraded an open pon; tile is exposed for chankan until the reaction resolves.
    KakanDeclared {
        /// The seat.
        seat: usize,
        /// The pon it adds to, as an index into the seat's melds.
        meld_index: usize,
        /// The added tile.
        tile: Tile,
    },
    /// A seat won the hand with full scoring breakdown.
    Won {
        /// The winning seat.
        seat: usize,
        /// The win, scored.
        scoring: ScoringResult,
    },
    /// Score transfers applied to all seats.
    ScoresAdjusted {
        /// Each seat's change of score, by seat.
        deltas: [i32; 4],
    },
    /// Live wall exhausted without a win; `tenpai` marks the seats that were
    /// tenpai (absent in older recordings, read as all noten).
    ExhaustiveDraw {
        /// Each seat's change of score (tenpai payments), by seat.
        deltas: [i32; 4],
        /// Which seats were tenpai.
        #[cfg_attr(feature = "serde", serde(default))]
        tenpai: [bool; 4],
    },
    /// A new hand began within the match.
    HandStarted {
        /// The dealer's seat.
        dealer: usize,
        /// The round wind.
        round_wind: RoundWind,
        /// The hand within the round, from 1.
        kyoku: u8,
        /// Honba sticks.
        honba: u8,
    },
    /// Hand ended in an abortive draw.
    AbortiveDraw {
        /// Why it was aborted.
        kind: AbortiveDrawKind,
    },
    /// Game session completed.
    #[cfg_attr(feature = "serde", serde(alias = "MatchEnded"))]
    GameEnded {
        /// Each seat's final score.
        scores: [i32; 4],
    },
}
