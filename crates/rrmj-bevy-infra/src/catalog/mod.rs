//! Logical media resolution over the bundled `assets/media/` folder and an optional active
//! user [`Pack`].

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use crate::packs::Pack;

/// All 37 distinct tile face IDs (`1m`–`9m`, `5mr`, `1p`–`9p`, `5pr`, `1s`–`9s`, `5sr`,
/// `e`, `s`, `w`, `n`, `wd`, `gd`, `rd`).
pub const TILE_IDS: [&str; 37] = [
    "1m", "2m", "3m", "4m", "5m", "5mr", "6m", "7m", "8m", "9m", "1p", "2p", "3p", "4p", "5p",
    "5pr", "6p", "7p", "8p", "9p", "1s", "2s", "3s", "4s", "5s", "5sr", "6s", "7s", "8s", "9s",
    "e", "s", "w", "n", "wd", "gd", "rd",
];

/// Canonical wind keys for default seat emblems (`east`, `south`, `west`, `north`).
pub const WIND_KEYS: [&str; 4] = ["east", "south", "west", "north"];

/// Resolves tile sprites, seat portraits, host portraits, and table backgrounds with
/// active-pack-over-base precedence.
#[derive(Debug, Clone)]
pub struct MediaCatalog {
    assets_dir: PathBuf,
    pack: Option<Pack>,
}

impl MediaCatalog {
    /// Creates a catalog rooted at `assets_dir` (expecting `media/` inside it), with an
    /// optional active user [`Pack`] whose files override the defaults.
    pub fn new(assets_dir: impl Into<PathBuf>, pack: Option<Pack>) -> Self {
        Self {
            assets_dir: assets_dir.into(),
            pack,
        }
    }

    /// The active pack's display name, if one is loaded.
    pub fn pack_name(&self) -> Option<&str> {
        self.pack.as_ref().map(|p| p.manifest.name.as_str())
    }

    /// Resolves a tile image (`1m`, `5pr`, `rd`, `back`, ...), checking the active pack's
    /// `tiles/` directory (`.png` then `.svg`) before falling back to `assets/media/tiles/`.
    pub fn tile_path(&self, id: &str) -> Option<PathBuf> {
        if let Some(pack) = &self.pack
            && let Some(found) = find_image(&pack.root.join("tiles"), id)
        {
            return Some(found);
        }
        find_image(&self.assets_dir.join("media/tiles"), id)
    }

    /// Resolves a seat portrait/emblem for `wind` (`east`/`south`/`west`/`north`).
    ///
    /// Precedence:
    /// 1. Active pack `[seats].human` (when `is_human`)
    /// 2. Active pack `[seats].<wind>`
    /// 3. Active pack `seats/<wind>.{png,svg}`
    /// 4. Base `assets/media/seats/<wind>.{png,svg}`
    pub fn seat_portrait_path(&self, wind: &str, is_human: bool) -> Option<PathBuf> {
        if let Some(pack) = &self.pack {
            if is_human
                && let Some(rel) = pack.manifest.seats.human.as_deref()
                && let Some(found) = pack.resolve_file(rel)
            {
                return Some(found);
            }
            let by_wind = match wind {
                "east" => pack.manifest.seats.east.as_deref(),
                "south" => pack.manifest.seats.south.as_deref(),
                "west" => pack.manifest.seats.west.as_deref(),
                "north" => pack.manifest.seats.north.as_deref(),
                _ => None,
            };
            if let Some(rel) = by_wind
                && let Some(found) = pack.resolve_file(rel)
            {
                return Some(found);
            }
            if let Some(found) = find_image(&pack.root.join("seats"), wind) {
                return Some(found);
            }
        }
        find_image(&self.assets_dir.join("media/seats"), wind)
    }

    /// Resolves the optional Main Menu host portrait from the active pack.
    pub fn host_portrait_path(&self) -> Option<PathBuf> {
        let pack = self.pack.as_ref()?;
        pack.manifest
            .table
            .host_portrait
            .as_deref()
            .and_then(|rel| pack.resolve_file(rel))
    }

    /// Resolves the optional custom table felt/background image from the active pack.
    pub fn table_background_path(&self) -> Option<PathBuf> {
        let pack = self.pack.as_ref()?;
        pack.manifest
            .table
            .background
            .as_deref()
            .and_then(|rel| pack.resolve_file(rel))
    }
}

fn find_image(dir: &Path, stem: &str) -> Option<PathBuf> {
    for ext in ["png", "svg"] {
        let path = dir.join(format!("{stem}.{ext}"));
        if path.is_file() {
            return Some(path);
        }
    }
    None
}
