//! Status pill badges (`DEALER`, `RIICHI`, `FURITEN`, `YOU`, neutral).

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::atoms::text::label;
use crate::tokens::metrics::SPACE;
use crate::tokens::palette::{
    CALL_BG, DANGER_BG, DEALER_BG, FURITEN_BG, FURITEN_FG, GOLD, IVORY, JADE, MIST, TRIM,
    VERMILION, WALNUT_RAISED,
};
use crate::tokens::typography::{Role, Theme};

/// Semantic tone of a pill badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    /// Dealer marker (gold on umber).
    Dealer,
    /// Active riichi declaration (ivory on vermilion).
    Riichi,
    /// Furiten warning (peach on dark rust).
    Furiten,
    /// Human / positive marker (ivory on jade).
    You,
    /// Neutral tag (mist on walnut).
    Neutral,
}

/// Spawns a compact pill badge and returns its entity.
pub fn badge(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    text: &str,
    tone: BadgeTone,
) -> Entity {
    let (bg, border, fg) = match tone {
        BadgeTone::Dealer => (DEALER_BG, GOLD, GOLD),
        BadgeTone::Riichi => (DANGER_BG, VERMILION, IVORY),
        BadgeTone::Furiten => (FURITEN_BG, VERMILION, FURITEN_FG),
        BadgeTone::You => (CALL_BG, JADE, IVORY),
        BadgeTone::Neutral => (WALNUT_RAISED, TRIM, MIST),
    };
    parent
        .spawn((
            Node {
                padding: UiRect::axes(px(SPACE[1]), px(2.0)),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(10.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn(label(theme, Role::Label, text, fg));
        })
        .id()
}
