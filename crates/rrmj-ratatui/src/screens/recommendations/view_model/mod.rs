//! The ways to win as plain values, read from the list's state; drawn by
//! [`super::view`].

use rrmj_core::rules::Recommendation;
use rrmj_i18n::t;
use rrmj_ratatui_ui::atoms::hint::Hint;

use super::Recommendations;
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// One line of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecLine {
    /// The list's heading.
    Title(String),
    /// A way to win: its number, shanten and how it wins, in the status tone.
    Heading(String),
    /// Plain text.
    Text(String),
    /// Muted text.
    Hint(String),
    /// An empty line.
    Blank,
}

/// What the list shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecommendationsVm {
    /// Every line.
    pub lines: Vec<RecLine>,
    /// The first line shown.
    pub scroll: usize,
    /// How to scroll and close it.
    pub hints: Vec<Hint>,
}

/// The lines for `candidates`.
pub fn lines(candidates: &[Recommendation]) -> Vec<RecLine> {
    let mut lines = vec![
        RecLine::Title(t!("recommendations-heading").into()),
        RecLine::Hint(t!("recommendations-order").into()),
        RecLine::Blank,
    ];
    if candidates.is_empty() {
        lines.push(RecLine::Text(t!("recommendations-none").into()));
    }
    for (index, path) in candidates.iter().enumerate() {
        lines.push(RecLine::Heading(t!(
            "recommendations-path",
            number = index + 1,
            shanten = path.shanten_label(),
            how = path.win_type_label()
        )));
        lines.extend(
            path.decomposition
                .format_lines()
                .into_iter()
                .map(|shape| RecLine::Text(format!("   {shape}"))),
        );
        lines.push(RecLine::Text(format!("   {}", path.summary_line())));
        let mut dora = Vec::new();
        if path.dora > 0 {
            dora.push(t!("recommendations-dora", count = path.dora));
        }
        if path.aka_dora > 0 {
            dora.push(t!("recommendations-aka", count = path.aka_dora));
        }
        if !dora.is_empty() {
            lines.push(RecLine::Text(format!("   {}", dora.join(", "))));
        }
        lines.push(RecLine::Blank);
    }
    lines
}

/// The list's view of `list`, naming `keys`' keys.
pub fn build(list: &Recommendations, keys: &Keybinds) -> RecommendationsVm {
    RecommendationsVm {
        lines: lines(list.candidates()),
        scroll: list.scroll(),
        hints: vec![
            key_hints::pair(
                keys,
                BindAction::ScrollUp,
                BindAction::ScrollDown,
                t!("hint-scroll"),
            ),
            key_hints::pair(
                keys,
                BindAction::PageUp,
                BindAction::PageDown,
                t!("hint-page"),
            ),
            key_hints::pair(
                keys,
                BindAction::Recommendations,
                BindAction::Back,
                t!("hint-close"),
            ),
        ],
    }
}
