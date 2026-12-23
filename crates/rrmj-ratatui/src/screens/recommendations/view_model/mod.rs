//! The ways to win as plain values, read from the list's state; drawn by
//! [`super::view`].

use rrmj_app::text::{SeatNames, way_heading, way_shape, way_worth};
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

/// The lines for `candidates`, the seats called `names`.
pub fn lines(candidates: &[Recommendation], names: SeatNames) -> Vec<RecLine> {
    let mut lines = vec![
        RecLine::Title(t!("recommendations-heading").into()),
        RecLine::Hint(t!("recommendations-order").into()),
        RecLine::Blank,
    ];
    if candidates.is_empty() {
        lines.push(RecLine::Text(t!("recommendations-none").into()));
    }
    for (index, way) in candidates.iter().enumerate() {
        lines.push(RecLine::Heading(t!(
            "recommendations-way",
            number = index + 1,
            way = way_heading(way, names)
        )));
        let details = way_shape(&way.decomposition).into_iter();
        let details = details.chain(way_worth(way));
        lines.extend(details.map(|line| RecLine::Text(format!("   {line}"))));
        lines.push(RecLine::Blank);
    }
    lines
}

/// The list's view of `list`, naming `keys`' keys.
pub fn build(list: &Recommendations, keys: &Keybinds) -> RecommendationsVm {
    RecommendationsVm {
        lines: lines(list.candidates(), list.names()),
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
