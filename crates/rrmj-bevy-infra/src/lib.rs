//! Bevy media IO for `rrmj`: SVG rasterization, PNG loading, pure-Rust Live2D Cubism
//! character animation and rendering (`mocari`), the default `assets/media/` catalog, and
//! user asset packs (custom tiles, table backgrounds, per-seat portraits, and Live2D rigs).
//!
//! Only the Bevy frontend uses this crate; the engine, use cases, localization, and
//! terminal frontend stay completely free of Bevy and `mocari`.

pub mod catalog;
pub mod error;
pub mod live2d;
pub mod media;
pub mod packs;
pub mod svg;

pub use catalog::{CALLOUT_KEYS, CharacterBinding, MediaCatalog, TILE_IDS, WIND_KEYS};
pub use error::Error;
pub use live2d::{
    LIVE2D_HOST_SIZE, LIVE2D_PORTRAIT_SIZE, Live2dInstance, Live2dStage, ReactionKind,
};
pub use media::TableMedia;
pub use packs::{CharacterSpec, Pack, PackManifest, PackSummary, SeatOverrides, TableOverrides};
