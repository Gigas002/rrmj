//! External user asset packs (`pack.toml`): custom tiles, backgrounds, per-seat static
//! portraits, and Live2D Cubism character rigs (`[characters.<id>]`) with custom motions,
//! expressions, and callout phrases.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::Error;

/// Metadata and asset overrides declared in a pack's `pack.toml`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackManifest {
    /// Display name of the pack.
    pub name: String,
    /// Optional author attribution.
    pub author: Option<String>,
    /// Optional pack version string.
    pub version: Option<String>,
    /// Short description shown in pack lists.
    pub description: Option<String>,
    /// Optional tabletop and menu visual overrides.
    #[serde(default)]
    pub table: TableOverrides,
    /// Optional per-seat avatar/portrait and Live2D character overrides.
    #[serde(default)]
    pub seats: SeatOverrides,
    /// Character definitions (static portraits or Live2D Cubism rigs).
    #[serde(default)]
    pub characters: BTreeMap<String, CharacterSpec>,
}

/// Optional tabletop artwork and host character overrides relative to the pack root.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableOverrides {
    /// Optional custom table felt/background image (PNG or SVG).
    pub background: Option<String>,
    /// Optional static host portrait shown on the Main Menu showcase card.
    pub host_portrait: Option<String>,
    /// Optional character ID from `[characters.<id>]` shown live on the Main Menu card.
    pub host_character: Option<String>,
    /// Optional custom TrueType/OpenType display font (`.ttf` / `.otf`) for headings & callouts.
    pub display_font: Option<String>,
}

/// Optional per-seat portrait/avatar paths and character IDs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatOverrides {
    /// Static portrait for the human player's seat (takes precedence over wind).
    pub human: Option<String>,
    /// Static portrait for the East wind seat.
    pub east: Option<String>,
    /// Static portrait for the South wind seat.
    pub south: Option<String>,
    /// Static portrait for the West wind seat.
    pub west: Option<String>,
    /// Static portrait for the North wind seat.
    pub north: Option<String>,
    /// Character ID from `[characters.<id>]` for the human player's seat.
    pub human_character: Option<String>,
    /// Character ID from `[characters.<id>]` for the East wind seat.
    pub east_character: Option<String>,
    /// Character ID from `[characters.<id>]` for the South wind seat.
    pub south_character: Option<String>,
    /// Character ID from `[characters.<id>]` for the West wind seat.
    pub west_character: Option<String>,
    /// Character ID from `[characters.<id>]` for the North wind seat.
    pub north_character: Option<String>,
}

/// Character slot metadata supporting static portraits and Live2D Cubism 3/4/5 rigs.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterSpec {
    /// Optional static portrait fallback (PNG or SVG) relative to the pack root.
    pub portrait: Option<String>,
    /// Optional rig kind (`"static"` or `"live2d"`).
    pub kind: Option<String>,
    /// Relative path to a Live2D `.model3.json` descriptor inside the pack.
    pub model: Option<String>,
    /// Optional framing zoom multiplier (`0.1..=10.0`, default `1.0`).
    pub scale: Option<f32>,
    /// Optional horizontal framing offset in normalized stage units (`-5.0..=5.0`, default `0.0`).
    pub offset_x: Option<f32>,
    /// Optional vertical framing offset in normalized stage units (`-5.0..=5.0`, default `0.0`).
    pub offset_y: Option<f32>,
    /// Optional `.motion3.json` paths keyed by reaction (`idle`, `pon`, `chi`, `kan`, `riichi`, `ron`, `tsumo`, `draw`, `discard`).
    #[serde(default)]
    pub motions: BTreeMap<String, String>,
    /// Optional `.exp3.json` paths keyed by reaction name.
    #[serde(default)]
    pub expressions: BTreeMap<String, String>,
    /// Optional custom callout phrases keyed by event (`pon`, `chi`, `kan`, `riichi`, `ron`, `tsumo`).
    #[serde(default)]
    pub phrases: BTreeMap<String, String>,
}

/// A validated asset pack directory on disk.
#[derive(Debug, Clone, PartialEq)]
pub struct Pack {
    /// Folder containing `pack.toml` and media files.
    pub root: PathBuf,
    /// Parsed and validated manifest.
    pub manifest: PackManifest,
}

/// Lightweight summary returned when scanning pack directories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackSummary {
    /// Folder name (ID used with `--pack`).
    pub id: String,
    /// Display name from `pack.toml`.
    pub name: String,
    /// Optional description from `pack.toml`.
    pub description: Option<String>,
    /// Full path to the pack folder.
    pub root: PathBuf,
}

impl Pack {
    /// Reads and validates a pack from `dir` (which must contain `pack.toml`).
    ///
    /// # Errors
    ///
    /// [`Error::Read`], [`Error::InvalidPack`], or [`Error::UnsafePath`] if any declared
    /// path attempts to leave `dir`.
    pub fn open(dir: &Path) -> Result<Self, Error> {
        let manifest_path = dir.join("pack.toml");
        let text = fs::read_to_string(&manifest_path).map_err(|source| Error::Read {
            path: manifest_path.clone(),
            source,
        })?;
        let manifest: PackManifest = toml::from_str(&text).map_err(|err| Error::InvalidPack {
            path: manifest_path.clone(),
            detail: err.message().to_owned(),
        })?;
        validate_manifest(&manifest, &manifest_path)?;
        Ok(Self {
            root: dir.to_owned(),
            manifest,
        })
    }

    /// Resolves a relative path inside the pack if it is safe and exists as a file.
    pub fn resolve_file(&self, relative: &str) -> Option<PathBuf> {
        if !is_safe_relative(relative) {
            return None;
        }
        let path = self.root.join(relative);
        path.is_file().then_some(path)
    }
}

/// Resolves a `--pack` value: either an existing directory path or a pack folder name found
/// in `search_roots` (in priority order, e.g. user packs first, then bundled `assets/packs`).
///
/// # Errors
///
/// [`Error::PackNotFound`] if no matching pack exists, or any error from [`Pack::open`].
pub fn load_pack(spec: &str, search_roots: &[&Path]) -> Result<Pack, Error> {
    let as_path = Path::new(spec);
    if as_path.is_dir() && as_path.join("pack.toml").is_file() {
        return Pack::open(as_path);
    }
    if is_safe_relative(spec) && !spec.contains('/') && !spec.contains('\\') {
        for root in search_roots {
            let candidate = root.join(spec);
            if candidate.is_dir() && candidate.join("pack.toml").is_file() {
                return Pack::open(&candidate);
            }
        }
    }
    Err(Error::PackNotFound {
        name: spec.to_owned(),
    })
}

/// Discovers valid packs across `search_roots`, deduplicated by folder ID (earlier roots win).
pub fn discover_packs(search_roots: &[&Path]) -> Vec<PackSummary> {
    let mut found = BTreeMap::new();
    for root in search_roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            let Some(id) = dir.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if found.contains_key(id) {
                continue;
            }
            if let Ok(pack) = Pack::open(&dir) {
                found.insert(
                    id.to_owned(),
                    PackSummary {
                        id: id.to_owned(),
                        name: pack.manifest.name,
                        description: pack.manifest.description,
                        root: dir,
                    },
                );
            }
        }
    }
    found.into_values().collect()
}

fn validate_manifest(manifest: &PackManifest, manifest_path: &Path) -> Result<(), Error> {
    if manifest.name.trim().is_empty() {
        return Err(Error::InvalidPack {
            path: manifest_path.to_owned(),
            detail: "pack name must not be empty".into(),
        });
    }
    let paths = [
        manifest.table.background.as_deref(),
        manifest.table.host_portrait.as_deref(),
        manifest.table.display_font.as_deref(),
        manifest.seats.human.as_deref(),
        manifest.seats.east.as_deref(),
        manifest.seats.south.as_deref(),
        manifest.seats.west.as_deref(),
        manifest.seats.north.as_deref(),
    ];
    for rel in paths.into_iter().flatten() {
        check_safe(rel, manifest_path)?;
    }
    for (id, character) in &manifest.characters {
        if let Some(rel) = character.portrait.as_deref() {
            check_safe(rel, manifest_path)?;
        }
        if let Some(rel) = character.model.as_deref() {
            check_safe(rel, manifest_path)?;
        }
        for rel in character.motions.values() {
            check_safe(rel, manifest_path)?;
        }
        for rel in character.expressions.values() {
            check_safe(rel, manifest_path)?;
        }
        if let Some(scale) = character.scale
            && (!scale.is_finite() || !(0.1..=10.0).contains(&scale))
        {
            return Err(Error::InvalidPack {
                path: manifest_path.to_owned(),
                detail: format!("characters.{id}.scale must be within 0.1..=10.0"),
            });
        }
        for (axis, offset) in [
            ("offset_x", character.offset_x),
            ("offset_y", character.offset_y),
        ] {
            if let Some(val) = offset
                && (!val.is_finite() || !(-5.0..=5.0).contains(&val))
            {
                return Err(Error::InvalidPack {
                    path: manifest_path.to_owned(),
                    detail: format!("characters.{id}.{axis} must be within -5.0..=5.0"),
                });
            }
        }
    }
    let character_refs = [
        (
            "table.host_character",
            manifest.table.host_character.as_deref(),
        ),
        (
            "seats.human_character",
            manifest.seats.human_character.as_deref(),
        ),
        (
            "seats.east_character",
            manifest.seats.east_character.as_deref(),
        ),
        (
            "seats.south_character",
            manifest.seats.south_character.as_deref(),
        ),
        (
            "seats.west_character",
            manifest.seats.west_character.as_deref(),
        ),
        (
            "seats.north_character",
            manifest.seats.north_character.as_deref(),
        ),
    ];
    for (field, id) in character_refs {
        if let Some(id) = id
            && !manifest.characters.contains_key(id)
        {
            return Err(Error::InvalidPack {
                path: manifest_path.to_owned(),
                detail: format!("{field} references unknown character `{id}`"),
            });
        }
    }
    Ok(())
}

fn check_safe(relative: &str, manifest_path: &Path) -> Result<(), Error> {
    if is_safe_relative(relative) {
        Ok(())
    } else {
        Err(Error::UnsafePath {
            manifest: manifest_path.to_owned(),
            relative: relative.to_owned(),
        })
    }
}

/// Returns `true` iff `relative` is a non-empty relative path with only normal components
/// (no `..`, root dir, or drive prefix).
pub(crate) fn is_safe_relative(relative: &str) -> bool {
    if relative.is_empty() {
        return false;
    }
    let mut has_normal = false;
    for comp in Path::new(relative).components() {
        match comp {
            Component::Normal(_) => has_normal = true,
            _ => return false,
        }
    }
    has_normal
}
