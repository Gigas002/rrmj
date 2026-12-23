//! Errors reported while reading media files or user asset packs. Every variant names
//! the path that failed.

#[cfg(test)]
mod tests;

use std::io;
use std::path::PathBuf;

/// Failure while loading or validating media or an asset pack.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A file or directory could not be read.
    #[error("cannot read {}: {source}", path.display())]
    Read {
        /// The path that failed to read.
        path: PathBuf,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// A file exceeded the maximum allowed media size.
    #[error("{}: media file exceeds maximum size of {limit} bytes", path.display())]
    TooLarge {
        /// The oversized file path.
        path: PathBuf,
        /// Maximum permitted byte length.
        limit: u64,
    },
    /// A relative path in a pack manifest tried to escape its root directory.
    #[error("{}: path `{relative}` escapes pack root", manifest.display())]
    UnsafePath {
        /// The manifest that contained the path.
        manifest: PathBuf,
        /// The rejected relative path.
        relative: String,
    },
    /// A `pack.toml` manifest could not be parsed.
    #[error("{}: invalid pack manifest: {detail}", path.display())]
    InvalidPack {
        /// The manifest path.
        path: PathBuf,
        /// Parse or validation detail.
        detail: String,
    },
    /// An SVG file could not be parsed or rasterized.
    #[error("{}: invalid SVG: {detail}", path.display())]
    InvalidSvg {
        /// The SVG path.
        path: PathBuf,
        /// Failure detail.
        detail: String,
    },
    /// A PNG or raster image could not be decoded.
    #[error("{}: invalid image: {detail}", path.display())]
    InvalidImage {
        /// The image path.
        path: PathBuf,
        /// Failure detail.
        detail: String,
    },
    /// A Live2D Cubism model, motion, or expression asset could not be loaded.
    #[error("{}: invalid Live2D asset: {detail}", path.display())]
    InvalidLive2d {
        /// The Live2D descriptor or data path that failed.
        path: PathBuf,
        /// Failure detail.
        detail: String,
    },
    /// A requested asset pack was not found in any search root.
    #[error("asset pack `{name}` not found")]
    PackNotFound {
        /// The requested pack name or path.
        name: String,
    },
}
