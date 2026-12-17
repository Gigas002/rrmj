/// Table wind for the current round (East or South half).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RoundWind {
    /// The East round.
    East,
    /// The South round.
    South,
}

impl RoundWind {
    /// Its name in recordings: `east` or `south`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::East => "east",
            Self::South => "south",
        }
    }
}

/// How many round winds to play before the game session ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GameLength {
    /// East 1–4 only.
    EastOnly,
    /// East 1–4 then South 1–4 (standard hanchan).
    Hanchan,
}

/// Reason an in-progress hand ended in an abortive draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AbortiveDrawKind {
    /// Nine or more different terminals and honors in a starting hand (kyuushu kyuuhai).
    NineTerminals,
    /// The same wind discarded by all four seats on their first turns (suufon renda).
    FourWinds,
    /// Four kans by more than one seat (suukaikan).
    FourKongs,
    /// All four seats in riichi (suucha riichi).
    FourRiichis,
}

/// Phase of a multi-hand game session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GamePhase {
    /// A hand is in play.
    InHand,
    /// The match is over.
    Ended,
}

/// Outcome of a single hand for match-flow bookkeeping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandOutcome {
    /// Won.
    Win {
        /// The winning seats, more than one on a multiple ron.
        winners: Vec<usize>,
    },
    /// The live wall ran out.
    ExhaustiveDraw,
    /// Aborted; why.
    AbortiveDraw(AbortiveDrawKind),
}
