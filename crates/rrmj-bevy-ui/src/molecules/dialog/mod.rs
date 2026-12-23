//! Centered walnut lacquer modal dialog over a dimmed felt backdrop.

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::atoms::text::label;
use crate::tokens::metrics::{PANEL_RADIUS, SPACE};
use crate::tokens::palette::{FELT_DEEP, GOLD, IVORY, TRIM, WALNUT};
use crate::tokens::typography::{Role, Theme};

/// Spawns a full-screen dimmed backdrop with a centered lacquer modal titled `title`,
/// invoking `body` to populate the inner vertical column.
pub fn dialog(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    title: &str,
    width: f32,
    accent: bool,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) -> Entity {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                width: percent(100.0),
                height: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(FELT_DEEP.with_alpha(0.80)),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: px(width),
                        max_width: percent(94.0),
                        max_height: percent(90.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(px(SPACE[4])),
                        row_gap: px(SPACE[2]),
                        border: UiRect::all(px(2.0)),
                        border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                        ..default()
                    },
                    BackgroundColor(WALNUT),
                    BorderColor::all(if accent { GOLD } else { TRIM }),
                ))
                .with_children(|panel| {
                    panel.spawn(label(
                        theme,
                        Role::Heading,
                        title,
                        if accent { GOLD } else { IVORY },
                    ));
                    panel.spawn((
                        Node {
                            width: percent(100.0),
                            height: px(1.0),
                            margin: UiRect::vertical(px(SPACE[0])),
                            ..default()
                        },
                        BackgroundColor(TRIM),
                        Pickable::IGNORE,
                    ));
                    body(panel);
                });
        })
        .id()
}
