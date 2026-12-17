//! What a piece of text means, by which a [`Theme`] picks its style: widgets name a tone,
//! never a colour.

use ratatui::style::{Modifier, Style};

use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// The role of a piece of text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    /// Body text.
    #[default]
    Text,
    /// Hints and labels.
    Hint,
    /// Text pushed back further than hints.
    Muted,
    /// Titles.
    Title,
    /// The selected entry.
    Selected,
    /// Scores and the status line.
    Status,
    /// Whose turn it is.
    Actor,
    /// Riichi.
    Riichi,
    /// Dora.
    Dora,
    /// Danger: a discard that deals in.
    Danger,
    /// Safety: a safe discard.
    Safe,
    /// The title art.
    Logo,
}

impl Tone {
    /// The style of this tone in `theme`; `pulsing` makes the actor and riichi tones blink.
    pub fn style(self, theme: &Theme, pulsing: bool) -> Style {
        match self {
            Self::Text => theme.text_style(),
            Self::Hint => theme.hint_style(),
            Self::Muted => theme.muted_style(),
            Self::Title => theme.title_style(),
            Self::Selected => theme.menu_selected_style(),
            Self::Status => theme.status_style(),
            Self::Actor => theme.actor_style(pulsing),
            Self::Riichi => theme.riichi_style(pulsing),
            Self::Dora => theme.dora_style(),
            Self::Danger => Style::new().fg(theme.danger).add_modifier(Modifier::BOLD),
            Self::Safe => Style::new().fg(theme.safe),
            Self::Logo => Style::new().fg(theme.logo).add_modifier(Modifier::BOLD),
        }
    }
}
