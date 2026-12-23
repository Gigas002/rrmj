//! One tile as text (`5p`), coloured red for a red five and emphasised by its role: the
//! selected tile, the one just drawn, the last discard, tiles matching the one selected,
//! dora. A row of them is the [`crate::molecules::tile_row`] molecule.

use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// How a tile stands out; one at a time, the strongest wins (see [`Emphasis::strongest`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Emphasis {
    /// None.
    #[default]
    Plain,
    /// A dora.
    Dora,
    /// The same tile as the one selected.
    Matched,
    /// The tile just drawn.
    Drawn,
    /// The last tile discarded.
    RecentDiscard,
    /// The tile under the cursor.
    Selected,
}

impl Emphasis {
    /// The strongest of the roles a tile has: selected, then last discard, then drawn,
    /// then matched, then dora.
    pub fn strongest(
        selected: bool,
        recent_discard: bool,
        drawn: bool,
        matched: bool,
        dora: bool,
    ) -> Self {
        [
            (selected, Self::Selected),
            (recent_discard, Self::RecentDiscard),
            (drawn, Self::Drawn),
            (matched, Self::Matched),
            (dora, Self::Dora),
        ]
        .into_iter()
        .find_map(|(has, emphasis)| has.then_some(emphasis))
        .unwrap_or_default()
    }
}

/// A tile as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileFace {
    /// Its text: `5p`, `E`, `5pr`.
    pub label: String,
    /// Whether it is a red five.
    pub red: bool,
    /// How it stands out.
    pub emphasis: Emphasis,
}

impl TileFace {
    /// A plain tile.
    pub fn new(label: impl Into<String>, red: bool) -> Self {
        Self {
            label: label.into(),
            red,
            emphasis: Emphasis::Plain,
        }
    }

    /// The tile with `emphasis`.
    #[must_use]
    pub fn emphasis(mut self, emphasis: Emphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    /// Its style in `theme`.
    pub fn style(&self, theme: &Theme) -> Style {
        let base = Style::new().fg(if self.red {
            theme.red_tile
        } else {
            theme.primary
        });
        match self.emphasis {
            Emphasis::Plain => base,
            Emphasis::Dora => theme.dora_style().add_modifier(Modifier::BOLD),
            Emphasis::Matched => base
                .fg(theme.selected)
                .add_modifier(Modifier::REVERSED | Modifier::BOLD),
            Emphasis::Drawn => base
                .fg(theme.accent)
                .add_modifier(Modifier::UNDERLINED | Modifier::BOLD),
            Emphasis::RecentDiscard => base
                .fg(theme.actor)
                .add_modifier(Modifier::UNDERLINED | Modifier::BOLD),
            Emphasis::Selected => base
                .fg(theme.selected)
                .add_modifier(Modifier::REVERSED | Modifier::BOLD | Modifier::UNDERLINED),
        }
    }

    /// The tile as a span.
    pub fn span(&self, theme: &Theme) -> Span<'static> {
        Span::styled(self.label.clone(), self.style(theme))
    }
}
