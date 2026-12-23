//! Horizontal progress meter (used for the live wall count and decision timers).

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::tokens::palette::{JADE, TRIM, WALNUT};

/// Spawns a horizontal meter track filled to `fraction` (clamped to `0.0..=1.0`).
pub fn meter(
    parent: &mut ChildSpawnerCommands,
    width: f32,
    height: f32,
    fraction: f32,
    fill_color: Color,
) -> Entity {
    let ratio = fraction.clamp(0.0, 1.0);
    parent
        .spawn((
            Node {
                width: px(width),
                height: px(height),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(height * 0.5)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WALNUT),
            BorderColor::all(TRIM),
            Pickable::IGNORE,
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    width: percent(ratio * 100.0),
                    height: percent(100.0),
                    ..default()
                },
                BackgroundColor(fill_color),
                Pickable::IGNORE,
            ));
        })
        .id()
}

/// Default jade wall progress bar.
pub fn wall_meter(parent: &mut ChildSpawnerCommands, width: f32, fraction: f32) -> Entity {
    meter(parent, width, 8.0, fraction, JADE)
}
