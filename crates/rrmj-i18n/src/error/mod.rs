//! What can be wrong with a language's texts.

use thiserror::Error as ThisError;

/// Why texts were refused; each names the file.
#[derive(Debug, Clone, PartialEq, Eq, ThisError)]
#[non_exhaustive]
pub enum Error {
    /// The language's name isn't one.
    #[error("`{0}` is not a language (`en`, `pt-BR`)")]
    Language(String),
    /// A file isn't Fluent.
    #[error("{origin}: line {line}: {detail}")]
    Syntax {
        /// The file.
        origin: String,
        /// The line, from 1.
        line: usize,
        /// What is wrong there.
        detail: String,
    },
    /// A key is defined twice in the language.
    #[error("{origin}: line {line}: `{key}` is defined twice")]
    Duplicate {
        /// The file with the second one.
        origin: String,
        /// The second one's line, from 1.
        line: usize,
        /// The key.
        key: String,
    },
    /// A message can't be written out: it has no text, or names something that isn't there.
    #[error("{origin}: line {line}: `{key}`: {detail}")]
    Message {
        /// The file.
        origin: String,
        /// The message's line, from 1.
        line: usize,
        /// The key.
        key: String,
        /// What is wrong with it.
        detail: String,
    },
}
