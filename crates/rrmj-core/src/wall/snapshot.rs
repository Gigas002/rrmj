use crate::Error;
use crate::tile::Tile;

use super::layout::WallLayout;
use super::{DEAD_WALL_SIZE, Wall};

/// Serializable wall partition for match recordings.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WallSnapshot {
    /// The live wall, drawn from its front.
    pub live: Vec<Tile>,
    /// The dead wall.
    pub dead: Vec<Tile>,
    /// Kans declared this hand.
    pub kan_count: u8,
    /// Replacement tiles taken; must equal `kan_count`.
    pub rinshan_taken: u8,
}

impl Wall {
    /// The wall as a snapshot.
    pub fn snapshot(&self) -> WallSnapshot {
        let layout = self.layout();
        WallSnapshot {
            live: layout.live().to_vec(),
            dead: layout.dead().to_vec(),
            kan_count: layout.kan_count(),
            rinshan_taken: layout.rinshan_taken(),
        }
    }

    /// The wall a snapshot saved.
    ///
    /// # Errors
    ///
    /// A snapshot that doesn't hold ([`WallLayout::validate`]).
    pub fn from_snapshot(snapshot: WallSnapshot) -> Result<Self, Error> {
        Ok(Self {
            layout: WallLayout::from_snapshot(snapshot)?,
        })
    }
}

impl WallLayout {
    /// The layout as a snapshot.
    pub fn snapshot(&self) -> WallSnapshot {
        WallSnapshot {
            live: self.live().to_vec(),
            dead: self.dead().to_vec(),
            kan_count: self.kan_count(),
            rinshan_taken: self.rinshan_taken(),
        }
    }

    /// The layout a snapshot saved.
    ///
    /// # Errors
    ///
    /// A snapshot that doesn't hold ([`WallLayout::validate`]).
    pub fn from_snapshot(snapshot: WallSnapshot) -> Result<Self, Error> {
        let layout = Self::from_parts_with_state(
            snapshot.live,
            snapshot.dead,
            snapshot.kan_count,
            snapshot.rinshan_taken,
        )?;
        if layout.dead().len() != DEAD_WALL_SIZE {
            return Err(Error::InvalidDeadWallSize {
                expected: DEAD_WALL_SIZE,
                actual: layout.dead().len(),
            });
        }
        Ok(layout)
    }
}
