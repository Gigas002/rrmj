//! Logical media resolution over the bundled `assets/media/` folder and an optional active
//! user [`Pack`].

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::packs::{CharacterSpec, Pack};

/// All 37 distinct tile face IDs (`1m`–`9m`, `5mr`, `1p`–`9p`, `5pr`, `1s`–`9s`, `5sr`,
/// `e`, `s`, `w`, `n`, `wd`, `gd`, `rd`).
pub const TILE_IDS: [&str; 37] = [
    "1m", "2m", "3m", "4m", "5m", "5mr", "6m", "7m", "8m", "9m", "1p", "2p", "3p", "4p", "5p",
    "5pr", "6p", "7p", "8p", "9p", "1s", "2s", "3s", "4s", "5s", "5sr", "6s", "7s", "8s", "9s",
    "e", "s", "w", "n", "wd", "gd", "rd",
];

/// Canonical wind keys for default seat emblems (`east`, `south`, `west`, `north`).
pub const WIND_KEYS: [&str; 4] = ["east", "south", "west", "north"];

/// Canonical callout banner keys (`chi`, `pon`, `kan`, `riichi`, `ron`, `tsumo`).
pub const CALLOUT_KEYS: [&str; 6] = ["chi", "pon", "kan", "riichi", "ron", "tsumo"];

/// Resolved Live2D character binding from the active user [`Pack`].
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterBinding {
    /// Character identifier declared under `[characters.<id>]`.
    pub id: String,
    /// Absolute path to the character's `.model3.json` descriptor inside the pack.
    pub model_path: PathBuf,
    /// Optional static portrait fallback inside the pack.
    pub portrait_path: Option<PathBuf>,
    /// Framing zoom multiplier (default `1.0`).
    pub scale: f32,
    /// Horizontal framing offset in normalized stage units (default `0.0`).
    pub offset_x: f32,
    /// Vertical framing offset in normalized stage units (default `0.0`).
    pub offset_y: f32,
    /// Resolved `.motion3.json` files keyed by lowercase reaction name (`idle`, `pon`, ...).
    pub motions: BTreeMap<String, PathBuf>,
    /// Resolved `.exp3.json` files keyed by lowercase reaction name.
    pub expressions: BTreeMap<String, PathBuf>,
    /// Custom callout phrases keyed by lowercase event name (`pon`, `chi`, `kan`, `riichi`, `ron`, `tsumo`).
    pub phrases: BTreeMap<String, String>,
}

/// Resolves tile sprites, seat portraits, host portraits, Live2D character bindings, and
/// table backgrounds with active-pack-over-base precedence.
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

    /// Resolves a static seat portrait/emblem for `wind` (`east`/`south`/`west`/`north`).
    ///
    /// Precedence:
    /// 1. Active pack `[seats].human` (when `is_human`)
    /// 2. Active pack `[seats].<wind>`
    /// 3. Static `portrait` on the seat's bound `[characters.<id>]`
    /// 4. Active pack `seats/<wind>.{png,svg}`
    /// 5. Base `assets/media/seats/<wind>.{png,svg}`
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
            if let Some(char_id) = seat_character_id(pack, wind, is_human)
                && let Some(spec) = pack.manifest.characters.get(char_id)
                && let Some(rel) = spec.portrait.as_deref()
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

    /// Resolves the optional Live2D character binding for a seat (`wind` in
    /// `"east" | "south" | "west" | "north"`).
    ///
    /// Precedence: `[seats].human_character` (when `is_human`), then `[seats].<wind>_character`.
    pub fn seat_character(&self, wind: &str, is_human: bool) -> Option<CharacterBinding> {
        let pack = self.pack.as_ref()?;
        let id = seat_character_id(pack, wind, is_human)?;
        let spec = pack.manifest.characters.get(id)?;
        resolve_live2d_binding(pack, id, spec)
    }

    /// Resolves the optional Main Menu host Live2D character binding from the active pack.
    pub fn host_character(&self) -> Option<CharacterBinding> {
        let pack = self.pack.as_ref()?;
        let id = pack.manifest.table.host_character.as_deref()?;
        let spec = pack.manifest.characters.get(id)?;
        resolve_live2d_binding(pack, id, spec)
    }

    /// Resolves the optional static Main Menu host portrait from the active pack.
    pub fn host_portrait_path(&self) -> Option<PathBuf> {
        let pack = self.pack.as_ref()?;
        if let Some(found) = pack
            .manifest
            .table
            .host_portrait
            .as_deref()
            .and_then(|rel| pack.resolve_file(rel))
        {
            return Some(found);
        }
        pack.manifest
            .table
            .host_character
            .as_deref()
            .and_then(|id| pack.manifest.characters.get(id))
            .and_then(|spec| spec.portrait.as_deref())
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

    /// Resolves a full-screen callout banner SVG/PNG (`chi`, `pon`, `kan`, `riichi`, `ron`,
    /// `tsumo`), checking the active pack's `callouts/` directory before falling back to
    /// `assets/media/callouts/`.
    pub fn callout_path(&self, key: &str) -> Option<PathBuf> {
        if let Some(pack) = &self.pack
            && let Some(found) = find_image(&pack.root.join("callouts"), key)
        {
            return Some(found);
        }
        find_image(&self.assets_dir.join("media/callouts"), key)
    }

    /// Resolves the optional custom TrueType/OpenType display font from the active pack.
    pub fn display_font_path(&self) -> Option<PathBuf> {
        let pack = self.pack.as_ref()?;
        pack.manifest
            .table
            .display_font
            .as_deref()
            .and_then(|rel| pack.resolve_file(rel))
    }
}

fn seat_character_id<'a>(pack: &'a Pack, wind: &str, is_human: bool) -> Option<&'a str> {
    if is_human && let Some(id) = pack.manifest.seats.human_character.as_deref() {
        return Some(id);
    }
    match wind {
        "east" => pack.manifest.seats.east_character.as_deref(),
        "south" => pack.manifest.seats.south_character.as_deref(),
        "west" => pack.manifest.seats.west_character.as_deref(),
        "north" => pack.manifest.seats.north_character.as_deref(),
        _ => None,
    }
}

fn resolve_live2d_binding(pack: &Pack, id: &str, spec: &CharacterSpec) -> Option<CharacterBinding> {
    let model_rel = spec.model.as_deref()?;
    let is_live2d = spec
        .kind
        .as_deref()
        .is_some_and(|k| k.eq_ignore_ascii_case("live2d"))
        || model_rel.ends_with(".model3.json");
    if !is_live2d {
        return None;
    }
    let model_path = pack.resolve_file(model_rel)?;
    let portrait_path = spec
        .portrait
        .as_deref()
        .and_then(|rel| pack.resolve_file(rel));
    let motions = spec
        .motions
        .iter()
        .filter_map(|(k, rel)| Some((k.to_ascii_lowercase(), pack.resolve_file(rel)?)))
        .collect();
    let expressions = spec
        .expressions
        .iter()
        .filter_map(|(k, rel)| Some((k.to_ascii_lowercase(), pack.resolve_file(rel)?)))
        .collect();
    let phrases = spec
        .phrases
        .iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .map(|(k, v)| (k.to_ascii_lowercase(), v.trim().to_owned()))
        .collect();
    Some(CharacterBinding {
        id: id.to_owned(),
        model_path,
        portrait_path,
        scale: spec.scale.unwrap_or(1.0),
        offset_x: spec.offset_x.unwrap_or(0.0),
        offset_y: spec.offset_y.unwrap_or(0.0),
        motions,
        expressions,
        phrases,
    })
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
