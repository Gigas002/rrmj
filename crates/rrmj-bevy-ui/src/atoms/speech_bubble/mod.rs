//! Animated callout speech bubble atom shown beside a seat's character stage during
//! calls (`Pon!`, `Chi!`, `Kan!`), `Riichi!`, and wins (`Ron!`, `Tsumo!`).

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::atoms::text::label;
use crate::tokens::metrics::{PANEL_RADIUS, SPACE};
use crate::tokens::palette::{
    CALL_BG, DANGER_BG, DEALER_BG, GOLD, IVORY, JADE, TRIM, VERMILION, WALNUT_RAISED,
};
use crate::tokens::typography::{Role, Theme};

/// Visual tone for a character speech callout bubble.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechTone {
    /// Open meld call (`Pon!`, `Chi!`, `Kan!`) — jade lacquer accent.
    Call,
    /// Riichi declaration (`Riichi!`) — vermilion and gold accent.
    Riichi,
    /// Winning declaration (`Ron!`, `Tsumo!`) — gold lacquer accent.
    Win,
    /// Neutral remark or custom pack phrase.
    Neutral,
}

impl SpeechTone {
    /// Returns `(background, border, foreground)` colors for this tone.
    pub const fn colors(self) -> (Color, Color, Color) {
        match self {
            Self::Call => (CALL_BG, JADE, IVORY),
            Self::Riichi => (DANGER_BG, VERMILION, GOLD),
            Self::Win => (DEALER_BG, GOLD, GOLD),
            Self::Neutral => (WALNUT_RAISED, TRIM, IVORY),
        }
    }
}

/// Spawns a styled callout speech bubble pill and returns its entity.
pub fn speech_bubble(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    text: &str,
    tone: SpeechTone,
) -> Entity {
    let (bg, border, fg) = tone.colors();
    parent
        .spawn((
            Node {
                padding: UiRect::axes(px(SPACE[2]), px(SPACE[0] + 2.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::all(px(PANEL_RADIUS + 4.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            Pickable::IGNORE,
        ))
        .with_children(|pill| {
            pill.spawn(label(theme, Role::Body, text, fg));
        })
        .id()
}
