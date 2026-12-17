//! The engine's [`enum@Error`]: an action that isn't legal, a recording that doesn't hold,
//! a setup that can't be played.

use thiserror::Error;

use crate::action::Action;
use crate::hand::MeldKind;
use crate::state::CallKind;
use crate::state::HandPhase;
use crate::tile::Tile;

/// Everything the engine refuses, each naming what it refused.
#[derive(Debug, Error)]
pub enum Error {
    /// A rules profile id no profile has; the id.
    #[error("unknown rules profile: {0}")]
    UnknownRulesProfile(String),

    /// Tile notation that doesn't parse; the text.
    #[error("invalid tile string: {0}")]
    InvalidTileString(String),

    /// A seat index outside 0-3; the index.
    #[error("invalid seat index: {0}")]
    InvalidSeat(usize),

    /// A seat's hand with the wrong number of tiles.
    #[error("hand for seat {seat} has {actual} tiles, expected {expected}")]
    InvalidHandTileCount {
        /// The seat.
        seat: usize,
        /// The count the phase requires.
        expected: usize,
        /// The count it has.
        actual: usize,
    },

    /// A meld with the wrong number of tiles for its kind.
    #[error("{kind:?} meld has {actual} tiles, expected {expected}")]
    InvalidMeldTileCount {
        /// The meld's kind.
        kind: MeldKind,
        /// The count the kind requires.
        expected: usize,
        /// The count it has.
        actual: usize,
    },

    /// A called meld (chi, pon, open kan) without the tile it called.
    #[error("{kind:?} meld requires a called tile")]
    MissingCalledTile {
        /// The meld's kind.
        kind: MeldKind,
    },

    /// A closed kan given a called tile.
    #[error("{kind:?} meld must not have a called tile")]
    UnexpectedCalledTile {
        /// The meld's kind.
        kind: MeldKind,
    },

    /// A draw from an empty live wall.
    #[error("live wall is exhausted")]
    LiveWallExhausted,

    /// A dead wall that isn't the size the rules require.
    #[error("dead wall has {actual} tiles, expected {expected}")]
    InvalidDeadWallSize {
        /// The size the rules require.
        expected: usize,
        /// Its size.
        actual: usize,
    },

    /// A wall of more than the 136 tiles in the set.
    #[error("wall has {actual} tiles, maximum is 136")]
    InvalidWallSize {
        /// Its size.
        actual: usize,
    },

    /// A wall whose layout doesn't hold.
    #[error("invalid wall: {detail}")]
    InvalidWall {
        /// What doesn't hold.
        detail: &'static str,
    },

    /// A discard or call of a tile the seat doesn't hold.
    #[error("tile {tile} is not in the concealed hand")]
    TileNotInHand {
        /// The tile.
        tile: Tile,
    },

    /// An action after the hand ended.
    #[error("hand has already ended")]
    HandEnded,

    /// An action from a seat whose turn it isn't.
    #[error("expected seat {expected} to act, got {actual}")]
    WrongActor {
        /// The seat whose turn it is.
        expected: usize,
        /// The seat that acted.
        actual: usize,
    },

    /// An action in a phase that doesn't take it.
    #[error("expected phase {expected:?}, got {actual:?}")]
    WrongPhase {
        /// The phase the action needs.
        expected: HandPhase,
        /// The hand's phase.
        actual: HandPhase,
    },

    /// An action the rules don't allow now.
    #[error("{action:?} is illegal in phase {phase:?}")]
    IllegalAction {
        /// The action.
        action: Action,
        /// The hand's phase.
        phase: HandPhase,
    },

    /// Tiles lost or duplicated: the count in play differs from the set's.
    #[error("expected {expected} tiles in play, found {actual}")]
    TileConservation {
        /// The set's size.
        expected: usize,
        /// The tiles found.
        actual: usize,
    },

    /// A tile that appears more often than the set holds it.
    #[error("tile {tile} appears {actual} times, the set has {expected}")]
    InvalidTileSet {
        /// The tile.
        tile: Tile,
        /// How often the set holds it.
        expected: usize,
        /// How often it appears.
        actual: usize,
    },

    /// A chi whose tiles aren't a run of one suit.
    #[error("invalid chii sequence: {tiles:?}")]
    InvalidChiSequence {
        /// The tiles.
        tiles: [Tile; 3],
    },

    /// A call (chi, pon, kan, ron) that doesn't hold.
    #[error("{kind:?} call invalid: {reason}")]
    InvalidCall {
        /// The call.
        kind: CallKind,
        /// Why it doesn't hold.
        reason: &'static str,
    },

    /// A response to a discard from a seat that can't respond to it.
    #[error("seat {seat} cannot respond to this discard")]
    NotReactingSeat {
        /// The seat.
        seat: usize,
    },

    /// A second response to the same discard.
    #[error("seat {seat} already responded")]
    AlreadyResponded {
        /// The seat.
        seat: usize,
    },

    /// A kan with no replacement tile left in the dead wall.
    #[error("rinshan tiles exhausted")]
    RinshanExhausted,

    /// A kan with no dora indicator left to reveal.
    #[error("no more dora indicators to reveal")]
    DoraRevealExhausted,

    /// A win declared with a hand that doesn't win.
    #[error("seat cannot win with the current hand")]
    CannotWin,

    /// Riichi declared when the rules don't allow it.
    #[error("seat cannot declare riichi")]
    CannotDeclareRiichi,

    /// A ron declared in furiten.
    #[error("seat is in furiten")]
    Furiten,

    /// A step after the match ended.
    #[error("match has ended")]
    GameEnded,

    /// A recording's events that don't follow from its own state.
    #[error("replay does not match engine state: {detail}")]
    ReplayMismatch {
        /// What differs.
        detail: &'static str,
    },

    /// A recording in a format this engine can't read; its version.
    #[error("unsupported recording format version: {0}")]
    UnsupportedFormatVersion(u32),

    /// A recording that fails validation.
    #[error("recording validation failed: {detail}")]
    InvalidRecording {
        /// What fails.
        detail: String,
    },
}
