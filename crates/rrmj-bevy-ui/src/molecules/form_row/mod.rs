//! Form key/value rows for setup and settings dialogs (read-only or clickable to cycle).

#[cfg(test)]
mod tests;

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::atoms::text::label;
use crate::tokens::metrics::{RADIUS, SPACE};
use crate::tokens::palette::{GOLD, IVORY, MIST, TRIM, WALNUT, WALNUT_RAISED};
use crate::tokens::typography::{Role, Theme};

/// Spawns a form row (`key` on the left, `value` on the right). When `editable` is true,
/// the row is a focusable/clickable Bevy `Button` and its entity is returned.
pub fn form_row(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    key: &str,
    value: &str,
    editable: bool,
    focused: bool,
) -> Entity {
    let bg = if editable { WALNUT_RAISED } else { WALNUT };
    let border = if focused { GOLD } else { TRIM };
    let mut row = parent.spawn((
        Node {
            width: percent(100.0),
            height: px(42.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::horizontal(px(SPACE[3])),
            border: UiRect::all(px(if focused { 1.5 } else { 1.0 })),
            border_radius: BorderRadius::all(px(RADIUS)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(border),
    ));
    if editable {
        row.insert((Button, Hovered::default()));
    } else {
        row.insert(Pickable::IGNORE);
    }
    row.with_children(|p| {
        p.spawn(label(
            theme,
            Role::Body,
            key,
            if editable { IVORY } else { MIST },
        ));
        let displayed = if editable {
            format!("<  {value}  >")
        } else {
            value.to_owned()
        };
        p.spawn(label(
            theme,
            Role::Score,
            displayed,
            if focused || !editable { GOLD } else { IVORY },
        ));
    });
    row.id()
}
