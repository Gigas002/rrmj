//! The wall: shuffled from a seed, the live and dead walls, and the dora indicators.

mod layout;
#[cfg(feature = "serde")]
mod snapshot;

#[cfg(test)]
mod tests;

pub use layout::{RINSHAN_START, WallLayout};
#[cfg(feature = "serde")]
pub use snapshot::WallSnapshot;

use rand::Rng;
use rand::seq::SliceRandom;

use crate::Error;
use crate::hand::{DEALER_HAND_SIZE, Hand, NON_DEALER_HAND_SIZE, validate_deal_counts};
use crate::rules::RulesConfig;
use crate::tile::{Tile, standard_set};

/// Tiles in the set.
pub const WALL_SIZE: usize = 136;
/// Tiles in the dead wall: the dora and ura-dora indicators and the kan replacements.
pub const DEAD_WALL_SIZE: usize = 14;
/// Tiles dealt: 13 to each seat and the dealer's 14th.
pub const INITIAL_DEAL_SIZE: usize = 53;
/// The live wall before the deal.
pub const LIVE_WALL_AFTER_SPLIT: usize = WALL_SIZE - DEAD_WALL_SIZE;
/// The live wall after the deal.
pub const LIVE_WALL_AFTER_DEAL: usize = LIVE_WALL_AFTER_SPLIT - INITIAL_DEAL_SIZE;

/// Shuffled wall with live and dead sections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wall {
    layout: WallLayout,
}

/// Result of dealing from a [`Wall`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DealResult {
    /// Each seat's dealt tiles, sorted.
    pub hands: [Hand; 4],
    /// The dealer's seat.
    pub dealer: usize,
    /// Tiles left to draw in the live wall.
    pub live_remaining: usize,
}

impl Wall {
    /// A wall shuffled by `rng`, with red fives if `rules` has them.
    pub fn new(rules: &RulesConfig, mut rng: impl Rng) -> Self {
        let mut tiles = standard_set(rules.aka_dora);
        tiles.shuffle(&mut rng);

        let dead = tiles.split_off(tiles.len() - DEAD_WALL_SIZE);
        let layout = WallLayout::new(tiles, dead).expect("standard wall layout is valid");

        Self { layout }
    }

    /// A wall from its live and dead parts, as given.
    ///
    /// # Errors
    ///
    /// Parts of the wrong size ([`Error::InvalidDeadWallSize`], [`Error::InvalidWallSize`]).
    pub fn from_parts(live: Vec<Tile>, dead: Vec<Tile>) -> Result<Self, Error> {
        Ok(Self {
            layout: WallLayout::new(live, dead)?,
        })
    }

    /// Its live and dead parts.
    pub fn layout(&self) -> &WallLayout {
        &self.layout
    }

    /// Tiles left to draw in the live wall.
    pub fn live_remaining(&self) -> usize {
        self.layout.live_remaining()
    }

    /// Every tile still in the live and dead walls (taken rinshan slots excluded).
    pub fn wall_tiles(&self) -> impl Iterator<Item = Tile> + '_ {
        self.layout.wall_tiles()
    }

    /// Tiles in the live and dead walls that no player holds yet.
    pub fn tiles_in_walls(&self) -> usize {
        self.layout.tiles_in_walls()
    }

    /// The dead wall.
    pub fn dead_wall(&self) -> &[Tile] {
        self.layout.dead()
    }

    /// The first dora indicator.
    pub fn dora_indicator(&self) -> Tile {
        self.layout.dora_indicator()
    }

    /// The dora indicators revealed: one, and one more per kan.
    pub fn dora_indicators(&self) -> Vec<Tile> {
        self.layout.dora_indicators()
    }

    /// The ura-dora indicators under them, one per dora indicator.
    pub fn ura_dora_indicators(&self) -> Vec<Tile> {
        self.layout.ura_dora_indicators()
    }

    /// Tiles drawn from the live wall so far, the deal included.
    pub fn live_drawn(&self) -> usize {
        self.layout.live_drawn()
    }

    /// Deals 13 tiles to each seat and a 14th to the dealer.
    pub fn deal(&mut self, dealer: usize) -> Result<DealResult, Error> {
        if dealer >= 4 {
            return Err(Error::InvalidSeat(dealer));
        }

        let mut hands = [Hand::empty(), Hand::empty(), Hand::empty(), Hand::empty()];

        for _ in 0..3 {
            for offset in 0..4 {
                let seat = (dealer + offset) % 4;
                for _ in 0..4 {
                    let tile = self.layout.draw_live()?;
                    hands[seat].concealed_mut().push(tile);
                }
            }
        }

        for offset in 0..4 {
            let seat = (dealer + offset) % 4;
            let tile = self.layout.draw_live()?;
            hands[seat].concealed_mut().push(tile);
        }

        let tile = self.layout.draw_live()?;
        hands[dealer].concealed_mut().push(tile);

        for hand in &mut hands {
            hand.sort_concealed();
        }

        validate_deal_counts(&hands, dealer)?;

        Ok(DealResult {
            hands,
            dealer,
            live_remaining: self.live_remaining(),
        })
    }

    /// Draws the next live tile.
    ///
    /// # Errors
    ///
    /// [`Error::LiveWallExhausted`] when none is left.
    pub fn draw_live(&mut self) -> Result<Tile, Error> {
        self.layout.draw_live()
    }

    /// Takes a kan's replacement tile and reveals the next dora indicator: returns both, in
    /// that order.
    ///
    /// # Errors
    ///
    /// [`Error::RinshanExhausted`], [`Error::DoraRevealExhausted`] or
    /// [`Error::LiveWallExhausted`] when the walls can't give them.
    pub fn apply_kan(&mut self) -> Result<(Tile, Tile), Error> {
        self.layout.apply_kan()
    }

    /// Kans declared this hand.
    pub const fn kan_count(&self) -> u8 {
        self.layout.kan_count()
    }
}

impl DealResult {
    /// Seat `seat`'s dealt tiles.
    pub fn hand(&self, seat: usize) -> &Hand {
        &self.hands[seat]
    }

    /// Tiles the dealer is dealt (14).
    pub fn dealer_hand_size(&self) -> usize {
        DEALER_HAND_SIZE
    }

    /// Tiles every other seat is dealt (13).
    pub fn non_dealer_hand_size(&self) -> usize {
        NON_DEALER_HAND_SIZE
    }
}
