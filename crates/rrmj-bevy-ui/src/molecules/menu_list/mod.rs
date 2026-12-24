//! Vertical list of menu buttons returning their entities in keyboard navigation order.

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::atoms::button::{ButtonKind, button};
use crate::tokens::metrics::SPACE;
use crate::tokens::typography::Theme;

/// Spawns a vertical list of menu buttons and returns their activation entities in order.
pub fn menu_list(parent: &mut ChildSpawnerCommands, theme: &Theme, labels: &[&str]) -> Vec<Entity> {
    let mut ids = Vec::with_capacity(labels.len());
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(SPACE[2]),
            ..default()
        })
        .with_children(|col| {
            for caption in labels {
                ids.push(button(col, theme, caption, ButtonKind::Menu));
            }
        });
    ids
}
