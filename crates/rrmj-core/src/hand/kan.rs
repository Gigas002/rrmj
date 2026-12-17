/// Completed kan meld shape on the table (open minkan vs closed ankan).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub enum KanForm {
    /// Called from a discard, or added to a pon.
    Open,
    /// Declared from four concealed tiles.
    Closed,
}
