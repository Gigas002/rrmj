//! A seat's tiles: the concealed ones and its melds ([`Meld`], [`MeldKind`]).

mod concealed;
mod kan;
mod meld;

#[cfg(test)]
mod tests;

pub use concealed::Concealed;
pub use kan::KanForm;
pub use meld::{Meld, MeldKind, MeldTileCount};

use crate::Error;

/// A player's hand: concealed tiles plus open melds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Hand {
    concealed: Concealed,
    melds: Vec<Meld>,
}

impl Hand {
    /// A hand of `concealed` tiles and `melds`.
    ///
    /// # Errors
    ///
    /// A meld that doesn't hold ([`Meld::validate`]).
    pub fn new(concealed: Concealed, melds: Vec<Meld>) -> Result<Self, Error> {
        let hand = Self { concealed, melds };
        hand.validate()?;
        Ok(hand)
    }

    /// A hand with no tiles.
    pub fn empty() -> Self {
        Self {
            concealed: Concealed::empty(),
            melds: Vec::new(),
        }
    }

    /// Closed (menzen): no called melds. Closed kans keep the hand closed.
    pub fn is_closed(&self) -> bool {
        self.melds.iter().all(|meld| meld.kind().is_closed_kan())
    }

    /// Its concealed tiles.
    pub fn concealed(&self) -> &Concealed {
        &self.concealed
    }

    /// Its concealed tiles, to change.
    pub fn concealed_mut(&mut self) -> &mut Concealed {
        &mut self.concealed
    }

    /// Its melds, in the order made.
    pub fn melds(&self) -> &[Meld] {
        &self.melds
    }

    /// Its melds, to change.
    pub fn melds_mut(&mut self) -> &mut Vec<Meld> {
        &mut self.melds
    }

    /// Its tiles, concealed and in melds.
    pub fn total_tiles(&self) -> usize {
        self.concealed.len() + self.melds.iter().map(|m| m.tiles().len()).sum::<usize>()
    }

    /// Checks each meld.
    ///
    /// # Errors
    ///
    /// The first meld that doesn't hold ([`Meld::validate`]).
    pub fn validate(&self) -> Result<(), Error> {
        for meld in &self.melds {
            meld.validate()?;
        }
        Ok(())
    }

    /// Sorts its concealed tiles.
    pub fn sort_concealed(&mut self) {
        self.concealed.sort();
    }
}

/// Number of tiles a complete four-player hand should contain at deal time.
pub const DEALER_HAND_SIZE: usize = 14;
/// Tiles every seat but the dealer is dealt.
pub const NON_DEALER_HAND_SIZE: usize = 13;

/// Checks a deal: each meld holds, the dealer has 14 tiles and the others 13.
///
/// # Errors
///
/// [`Error::InvalidSeat`], [`Error::InvalidHandTileCount`], or a meld's error.
pub fn validate_deal_counts(hands: &[Hand; 4], dealer: usize) -> Result<(), Error> {
    if dealer >= 4 {
        return Err(Error::InvalidSeat(dealer));
    }

    for (seat, hand) in hands.iter().enumerate() {
        hand.validate()?;
        let expected = if seat == dealer {
            DEALER_HAND_SIZE
        } else {
            NON_DEALER_HAND_SIZE
        };
        if hand.total_tiles() != expected {
            return Err(Error::InvalidHandTileCount {
                seat,
                expected,
                actual: hand.total_tiles(),
            });
        }
    }

    Ok(())
}
