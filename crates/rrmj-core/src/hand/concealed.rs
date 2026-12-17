use crate::tile::Tile;

/// Tiles held face-down (or before exposure).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Concealed {
    tiles: Vec<Tile>,
}

impl Concealed {
    /// No tiles.
    pub fn empty() -> Self {
        Self { tiles: Vec::new() }
    }

    /// `tiles`, sorted.
    pub fn from_tiles(mut tiles: Vec<Tile>) -> Self {
        tiles.sort();
        Self { tiles }
    }

    /// How many tiles.
    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    /// The tiles.
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    /// Adds `tile` at the end, unsorted.
    pub fn push(&mut self, tile: Tile) {
        self.tiles.push(tile);
    }

    /// Sorts the tiles.
    pub fn sort(&mut self) {
        self.tiles.sort();
    }

    /// Whether it holds `tile`, red or not as given.
    pub fn contains(&self, tile: Tile) -> bool {
        self.tiles.contains(&tile)
    }

    /// Removes one `tile`, red or not as given.
    ///
    /// # Errors
    ///
    /// [`Error::TileNotInHand`](crate::Error::TileNotInHand) when it holds none.
    pub fn remove(&mut self, tile: Tile) -> Result<(), crate::Error> {
        let pos = self
            .tiles
            .iter()
            .position(|t| *t == tile)
            .ok_or(crate::Error::TileNotInHand { tile })?;
        self.tiles.remove(pos);
        Ok(())
    }

    /// Removes one tile of `tile`'s face, red or not.
    ///
    /// # Errors
    ///
    /// [`Error::TileNotInHand`](crate::Error::TileNotInHand) when it holds none.
    pub fn remove_matching_identity(&mut self, tile: Tile) -> Result<(), crate::Error> {
        let pos = self
            .tiles
            .iter()
            .position(|t| t.matches_identity(tile))
            .ok_or(crate::Error::TileNotInHand { tile })?;
        self.tiles.remove(pos);
        Ok(())
    }
}
