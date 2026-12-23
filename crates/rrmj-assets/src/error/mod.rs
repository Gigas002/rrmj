//! What can be wrong with the assets.

use std::io;
use std::path::PathBuf;

use thiserror::Error as ThisError;

/// Why assets were refused; each names the file or the folder.
#[derive(Debug, ThisError)]
#[non_exhaustive]
pub enum Error {
    /// There is no assets folder.
    #[error("no assets folder at {}", .0.display())]
    NotFound(PathBuf),
    /// The program doesn't know where it is, so it can't look beside itself.
    #[error("cannot tell where the program is, to find assets/ beside it: {0}")]
    NoProgram(io::Error),
    /// A file or folder can't be read.
    #[error("cannot read {}: {source}", path.display())]
    Read {
        /// The file or folder.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
    /// A file or folder can't be written.
    #[error("cannot write {}: {source}", path.display())]
    Write {
        /// The file or folder.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
    /// The folder to write to has something in it.
    #[error("{} is not empty", .0.display())]
    NotEmpty(PathBuf),
    /// A language that isn't in the assets.
    #[error("no language `{language}` in {} (there is: {})", dir.display(), available.join(", "))]
    NoLanguage {
        /// The language asked for.
        language: String,
        /// Where the languages are.
        dir: PathBuf,
        /// Those there are.
        available: Vec<String>,
    },
    /// A language's texts are wrong.
    #[error(transparent)]
    Texts(#[from] rrmj_i18n::Error),
    /// A cheatsheet is wrong.
    #[error("{}: line {line}: {detail}", path.display())]
    Cheatsheet {
        /// The file.
        path: PathBuf,
        /// The line, from 1.
        line: usize,
        /// What is wrong.
        detail: String,
    },
    /// A translation has a text that English doesn't.
    #[error("{origin}: line {line}: `{key}` is not a text of the game (English has none)")]
    UnknownText {
        /// The file.
        origin: String,
        /// The line, from 1.
        line: usize,
        /// The key.
        key: String,
    },
    /// A translation names an argument its text isn't given.
    #[error("{origin}: line {line}: `{key}` has no argument `${argument}`")]
    UnknownArgument {
        /// The file.
        origin: String,
        /// The message's line, from 1.
        line: usize,
        /// The key.
        key: String,
        /// The argument.
        argument: String,
    },
    /// A file nothing reads: a wrong name or place.
    #[error("{}: not an asset the game reads", .0.display())]
    Stray(PathBuf),
}
