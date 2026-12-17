//! A short marker next to a name: ` RIICHI`, ` DEALER`, in its tone, blinking while it
//! pulses.

use ratatui::text::Span;

use crate::tokens::theme::Theme;
use crate::tokens::tone::Tone;

#[cfg(test)]
mod tests;

/// A marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    /// Its text, shown after a space.
    pub text: String,
    /// What it marks: riichi, the actor, the dealer's status.
    pub tone: Tone,
    /// Whether it blinks (an animation in progress).
    pub pulsing: bool,
}

impl Badge {
    /// A still badge.
    pub fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
            pulsing: false,
        }
    }

    /// The badge, blinking while `pulsing`.
    #[must_use]
    pub fn pulsing(mut self, pulsing: bool) -> Self {
        self.pulsing = pulsing;
        self
    }

    /// The badge as a span: a space, then its text.
    pub fn span(&self, theme: &Theme) -> Span<'static> {
        Span::styled(
            format!(" {}", self.text),
            self.tone.style(theme, self.pulsing),
        )
    }
}
