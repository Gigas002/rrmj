//! The use cases' error: one variant per failure a frontend can act on, each naming the
//! file or directory it concerns (docs/ARCHITECTURE.md §6).

use std::path::PathBuf;

#[cfg(test)]
mod tests;

/// What went wrong in a use case.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A file could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// A file or directory could not be written or created.
    #[error("cannot write {path}: {source}")]
    Write {
        /// The file or directory.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// A directory could not be listed.
    #[error("cannot list {path}: {source}")]
    List {
        /// The directory.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// Text that is not a recording: bad JSON, or a field missing or of the wrong type.
    #[error("{origin}: not a recording: {detail}")]
    Format {
        /// The file, or `<text>` for text given directly.
        origin: String,
        /// What the parser said.
        detail: String,
    },
    /// A recording that parses but that the engine rejects.
    #[error("{origin}: {source}")]
    Engine {
        /// The file, or `<text>` for text given directly.
        origin: String,
        /// The engine's reason.
        source: rrmj_core::Error,
    },
}
