//! Bevy media IO for `rrmj`: SVG rasterization, PNG loading, the default `assets/media/`
//! catalog, and user asset packs (custom tiles, table backgrounds, and per-seat character
//! portrait slots).
//!
//! Only the Bevy frontend uses this crate; the engine, use cases, localization, and
//! terminal frontend stay completely free of Bevy.

pub mod catalog;
pub mod error;
pub mod media;
pub mod packs;
pub mod svg;

pub use catalog::{MediaCatalog, TILE_IDS, WIND_KEYS};
pub use error::Error;
pub use media::TableMedia;
pub use packs::{CharacterSpec, Pack, PackManifest, PackSummary, SeatOverrides, TableOverrides};
