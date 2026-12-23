//! The rules cheatsheet: what `cheatsheet/<language>.toml` holds, as plain values. How it is
//! laid out is the frontend's.

use std::path::Path;

use serde::Deserialize;

use crate::Error;

#[cfg(test)]
mod tests;

/// The cheatsheet, in the order it is shown but for the title, which follows the legend.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cheatsheet {
    /// Its title.
    pub title: String,
    /// How to read it, a line each.
    #[serde(default)]
    pub legend: Vec<String>,
    /// Where to read more.
    pub footer: String,
    /// Its sections.
    #[serde(rename = "section")]
    pub sections: Vec<Section>,
}

/// A section: yaku, parts, or both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// Its title.
    pub title: String,
    /// What it is about, which chooses its colour.
    pub tone: Tone,
    /// Its yaku.
    #[serde(default)]
    pub yaku: Vec<YakuRow>,
    /// What else it holds.
    #[serde(default, rename = "part")]
    pub parts: Vec<Part>,
}

/// What a section is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    /// Yaku of a closed hand.
    Closed,
    /// Riichi and when the win comes.
    Timing,
    /// Yaku of the hand's shape.
    Pattern,
    /// The yakuman.
    Yakuman,
    /// Dora.
    Dora,
    /// Han, fu and points.
    Scoring,
    /// Everything else.
    Reference,
}

/// A yaku.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YakuRow {
    /// Its han, as shown: `1`, `3/2`, `*`.
    pub han: String,
    /// Its name.
    pub name: String,
    /// Its marks: `[C]`.
    #[serde(default)]
    pub tags: String,
    /// What it takes.
    pub note: String,
    /// A hand that has it.
    pub example: String,
}

/// A piece of a section, in this order: heading, text, table, note.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Part {
    /// Its heading.
    pub heading: Option<String>,
    /// Its lines before the table.
    pub text: Vec<String>,
    /// The table's head.
    pub head: Option<String>,
    /// The table's rows.
    pub rows: Vec<String>,
    /// The lines under the table.
    pub note: Vec<String>,
}

/// The cheatsheet `text`, read from the file `path`.
///
/// # Errors
///
/// [`Error::Cheatsheet`] with the line.
pub(crate) fn parse(path: &Path, text: &str) -> Result<Cheatsheet, Error> {
    toml::from_str(text).map_err(|error| {
        let before = error.span().and_then(|span| text.get(..span.start));
        Error::Cheatsheet {
            path: path.to_owned(),
            line: before.unwrap_or_default().matches('\n').count() + 1,
            detail: error.message().replace('\n', ", "),
        }
    })
}
