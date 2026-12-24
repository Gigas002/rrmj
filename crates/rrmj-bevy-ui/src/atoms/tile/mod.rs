//! Mahjong tile card atom: renders an SVG-rasterized [`ImageNode`] with a styled ivory
//! fallback, optional selection elevation, dora/red/recent accents, and click interactivity.

#[cfg(test)]
mod tests;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::atoms::text::label;
use crate::tokens::metrics::TILE_RADIUS;
use crate::tokens::palette::{GOLD, INK, IVORY, IVORY_EDGE, VERMILION};
use crate::tokens::typography::{Role, Theme};

/// Visual emphasis state of a single tile card.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TileState {
    /// Highlighted and lifted upward (active cursor / hover selection).
    pub selected: bool,
    /// Highlighted as a dora tile.
    pub dora: bool,
    /// Red five (aka dora) accent.
    pub red: bool,
    /// Most recent discard on the table.
    pub recent: bool,
    /// Extra left margin separating the 14th drawn tile from the rest of the hand.
    pub drawn_gap: bool,
    /// Whether clicking activates this tile (spawns Bevy `Button` + `Hovered`).
    pub interactive: bool,
}

/// Spawns a tile card using `image` (when loaded) or a crisp text fallback on ivory, and
/// returns its entity.
pub fn tile_card(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    image: Option<Handle<Image>>,
    fallback: &str,
    size: (f32, f32),
    state: TileState,
) -> Entity {
    let (w, h) = size;
    let border_color = if state.selected {
        GOLD
    } else if state.recent {
        VERMILION
    } else if state.dora {
        GOLD
    } else if state.red {
        VERMILION
    } else {
        IVORY_EDGE
    };
    let border_width = if state.selected || state.recent {
        2.5
    } else if state.dora || state.red {
        1.8
    } else {
        1.0
    };
    let node = Node {
        width: px(w),
        height: px(h),
        margin: UiRect {
            left: px(if state.drawn_gap { 14.0 } else { 0.0 }),
            bottom: px(if state.selected { 12.0 } else { 0.0 }),
            ..default()
        },
        border: UiRect::all(px(border_width)),
        border_radius: BorderRadius::all(px(TILE_RADIUS)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        overflow: Overflow::clip(),
        ..default()
    };

    let mut entity = parent.spawn((
        node,
        BackgroundColor(if image.is_some() { Color::NONE } else { IVORY }),
        BorderColor::all(border_color),
    ));
    if state.interactive {
        entity.insert((Button, Hovered::default()));
    } else {
        entity.insert(Pickable::IGNORE);
    }
    if let Some(handle) = image {
        entity.insert(ImageNode::new(handle));
    } else {
        let fg = if state.red { VERMILION } else { INK };
        entity.with_children(|p| {
            p.spawn(label(theme, Role::Label, fallback, fg));
        });
    }
    entity.id()
}
