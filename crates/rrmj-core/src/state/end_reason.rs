use crate::game::AbortiveDrawKind;

/// Why an in-progress hand ended.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HandEndReason {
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

impl HandEndReason {
    /// The first winner (the one who takes the sticks), on a win.
    pub fn primary_winner(&self) -> Option<usize> {
        match self {
            Self::Win { winners } => winners.first().copied(),
            _ => None,
        }
    }
}
