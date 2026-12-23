//! Loaded Bevy image handles for tiles, seat portraits, host portraits, and table artwork.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use bevy::asset::{Assets, Handle};
use bevy::ecs::resource::Resource;
use bevy::image::Image;

use crate::catalog::{CALLOUT_KEYS, MediaCatalog, TILE_IDS, WIND_KEYS};
use crate::error::Error;
use crate::svg::load_image_file;

/// Default rasterization size for SVG tile sprites (2× crisp HiDPI over 52×72 hand tiles).
pub const TILE_RASTER_SIZE: (u32, u32) = (104, 144);
/// Default rasterization size for SVG seat portraits/emblems (2× over 56×56 slots).
pub const SEAT_RASTER_SIZE: (u32, u32) = (112, 112);
/// Default rasterization size for full-screen calligraphic callout banners (`900×220`).
pub const CALLOUT_RASTER_SIZE: (u32, u32) = (900, 220);

/// Bevy [`Resource`] holding every loaded tile face, tile back, seat portrait, callout
/// banner, and optional pack artwork.
#[derive(Resource, Default, Clone)]
pub struct TableMedia {
    tiles: BTreeMap<String, Handle<Image>>,
    tile_back: Option<Handle<Image>>,
    wind_portraits: BTreeMap<String, Handle<Image>>,
    callouts: BTreeMap<String, Handle<Image>>,
    human_portrait: Option<Handle<Image>>,
    host_portrait: Option<Handle<Image>>,
    table_background: Option<Handle<Image>>,
    pack_name: Option<String>,
}

impl TableMedia {
    /// Loads every available tile, seat portrait, and pack override from `catalog` into
    /// `images`.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] if a present SVG or PNG file cannot be decoded.
    pub fn load(catalog: &MediaCatalog, images: &mut Assets<Image>) -> Result<Self, Error> {
        let mut media = Self {
            pack_name: catalog.pack_name().map(str::to_owned),
            ..Self::default()
        };
        let (tw, th) = TILE_RASTER_SIZE;
        for id in TILE_IDS {
            if let Some(path) = catalog.tile_path(id) {
                let img = load_image_file(&path, tw, th)?;
                media.tiles.insert(id.to_owned(), images.add(img));
            }
        }
        if let Some(path) = catalog.tile_path("back") {
            let img = load_image_file(&path, tw, th)?;
            media.tile_back = Some(images.add(img));
        }
        let (sw, sh) = SEAT_RASTER_SIZE;
        for wind in WIND_KEYS {
            if let Some(path) = catalog.seat_portrait_path(wind, false) {
                let img = load_image_file(&path, sw, sh)?;
                media
                    .wind_portraits
                    .insert(wind.to_owned(), images.add(img));
            }
        }
        // Check if the active pack supplies a dedicated human portrait override.
        if let Some(human_path) = catalog.seat_portrait_path("east", true)
            && catalog.seat_portrait_path("east", false).as_ref() != Some(&human_path)
        {
            let img = load_image_file(&human_path, sw, sh)?;
            media.human_portrait = Some(images.add(img));
        }
        if let Some(path) = catalog.host_portrait_path() {
            let img = load_image_file(&path, 256, 320)?;
            media.host_portrait = Some(images.add(img));
        }
        if let Some(path) = catalog.table_background_path() {
            let img = load_image_file(&path, 1280, 720)?;
            media.table_background = Some(images.add(img));
        }
        let (cw, ch) = CALLOUT_RASTER_SIZE;
        for key in CALLOUT_KEYS {
            if let Some(path) = catalog.callout_path(key) {
                let img = load_image_file(&path, cw, ch)?;
                media.callouts.insert(key.to_owned(), images.add(img));
            }
        }
        Ok(media)
    }

    /// Image handle for a full-screen callout banner (`"chi"`, `"pon"`, `"kan"`, `"riichi"`,
    /// `"ron"`, `"tsumo"`).
    pub fn callout(&self, key: &str) -> Option<Handle<Image>> {
        self.callouts.get(key).cloned()
    }

    /// Image handle for a canonical lowercase tile ID (e.g. `"1m"`, `"5pr"`, `"rd"`).
    pub fn tile(&self, id: &str) -> Option<Handle<Image>> {
        self.tiles.get(id).cloned()
    }

    /// Image handle for the face-down tile back.
    pub fn tile_back(&self) -> Option<Handle<Image>> {
        self.tile_back.clone()
    }

    /// Image handle for a seat portrait (`wind` in `"east" | "south" | "west" | "north"`).
    pub fn seat_portrait(&self, wind: &str, is_human: bool) -> Option<Handle<Image>> {
        if is_human && let Some(handle) = &self.human_portrait {
            return Some(handle.clone());
        }
        self.wind_portraits.get(wind).cloned()
    }

    /// Optional Main Menu host portrait supplied by an asset pack.
    pub fn host_portrait(&self) -> Option<Handle<Image>> {
        self.host_portrait.clone()
    }

    /// Optional tabletop background image supplied by an asset pack.
    pub fn table_background(&self) -> Option<Handle<Image>> {
        self.table_background.clone()
    }

    /// Display name of the active asset pack, if any.
    pub fn pack_name(&self) -> Option<&str> {
        self.pack_name.as_deref()
    }

    /// Number of loaded tile faces.
    pub fn tile_count(&self) -> usize {
        self.tiles.len()
    }
}
