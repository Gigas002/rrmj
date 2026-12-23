//! Seat nameplate molecule with a 48×48 portrait/avatar slot (renders user pack portraits
//! or default wind emblems), player name, monospace score, and dealer/riichi/furiten badges.

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::atoms::badge::{BadgeTone, badge};
use crate::atoms::text::label;
use crate::tokens::metrics::{AVATAR, PANEL_RADIUS, SPACE};
use crate::tokens::palette::{GOLD, IVORY, TRIM, WALNUT, WALNUT_RAISED};
use crate::tokens::typography::{Role, Theme};

/// Plain values describing one seat nameplate (no domain types).
#[derive(Clone)]
pub struct SeatCardProps {
    /// Formatted seat label (e.g. `"East (You)"`).
    pub name: String,
    /// Fallback wind text shown inside the avatar slot when no portrait image is loaded.
    pub wind_short: String,
    /// Formatted score text (e.g. `"25,000"`).
    pub score: String,
    /// Optional portrait/emblem image handle (from `rrmj-bevy-infra` or a custom pack).
    pub portrait: Option<Handle<Image>>,
    /// Whether this seat is the dealer.
    pub dealer: bool,
    /// Whether this seat has declared riichi.
    pub riichi: bool,
    /// Whether this seat is in furiten (shown for the human seat).
    pub furiten: bool,
    /// Whether it is currently this seat's turn (gold border highlight).
    pub active: bool,
    /// Dealer badge text (localized by the caller).
    pub dealer_label: String,
    /// Riichi badge text (localized by the caller).
    pub riichi_label: String,
    /// Furiten badge text (localized by the caller).
    pub furiten_label: String,
}

/// Spawns a seat nameplate card and returns its entity.
pub fn seat_card(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    props: &SeatCardProps,
) -> Entity {
    parent
        .spawn((
            Node {
                min_width: px(236.0),
                padding: UiRect::all(px(SPACE[1])),
                column_gap: px(SPACE[2]),
                align_items: AlignItems::Center,
                border: UiRect::all(px(if props.active { 2.0 } else { 1.0 })),
                border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                ..default()
            },
            BackgroundColor(WALNUT),
            BorderColor::all(if props.active { GOLD } else { TRIM }),
            Pickable::IGNORE,
        ))
        .with_children(|card| {
            // 48x48 portrait / avatar slot (custom character pack or default wind crest)
            let mut slot = card.spawn((
                Node {
                    width: px(AVATAR),
                    height: px(AVATAR),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(AVATAR * 0.5)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(WALNUT_RAISED),
                BorderColor::all(if props.dealer { GOLD } else { TRIM }),
                Pickable::IGNORE,
            ));
            if let Some(handle) = &props.portrait {
                slot.insert(ImageNode::new(handle.clone()));
            } else {
                slot.with_children(|av| {
                    av.spawn(label(
                        theme,
                        Role::Action,
                        &props.wind_short,
                        if props.dealer { GOLD } else { IVORY },
                    ));
                });
            }

            // Name, score, and status badges
            card.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|col| {
                col.spawn(label(theme, Role::Note, &props.name, IVORY));
                col.spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(SPACE[1]),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|row| {
                    row.spawn(label(theme, Role::Score, &props.score, GOLD));
                    if props.dealer && !props.dealer_label.is_empty() {
                        badge(row, theme, &props.dealer_label, BadgeTone::Dealer);
                    }
                    if props.riichi && !props.riichi_label.is_empty() {
                        badge(row, theme, &props.riichi_label, BadgeTone::Riichi);
                    }
                    if props.furiten && !props.furiten_label.is_empty() {
                        badge(row, theme, &props.furiten_label, BadgeTone::Furiten);
                    }
                });
            });
        })
        .id()
}
