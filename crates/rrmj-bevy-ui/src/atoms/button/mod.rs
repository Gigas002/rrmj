//! Accessible focusable/clickable button built on Bevy `ui_widgets::Button`, with the
//! [`Controls`] plugin keeping hover, focus, pressed, and disabled visuals in sync.

#[cfg(test)]
mod tests;

use bevy::input_focus::InputFocus;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{InteractionDisabled, Pressed};
use bevy::ui_widgets::Button;

use crate::atoms::text::label;
use crate::tokens::metrics::{MENU_WIDTH, RADIUS, ROW, SPACE};
use crate::tokens::palette::{
    CALL_BG, DANGER_BG, GOLD, IVORY, JADE, MIST, QUIET, TRIM, VERMILION, WALNUT, WALNUT_HOVER,
    WALNUT_PRESS, WALNUT_RAISED,
};
use crate::tokens::typography::{Role, Theme};

/// Visual intent and layout of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// Left-aligned main-menu entry with leading diamond focus marker.
    Menu,
    /// Primary call-to-action (e.g. Start match, Continue).
    Primary,
    /// Standard dialog / secondary control.
    Neutral,
    /// Table call action (Chi, Pon, Kan).
    Call,
    /// High-priority or destructive action (Ron, Tsumo, Riichi, Quit).
    Danger,
}

#[derive(Component)]
struct Parts {
    kind: ButtonKind,
    label: Entity,
    marker: Option<Entity>,
}

/// Spawns a focusable button and returns its entity (attach a screen action component and
/// listen for `On<Activate>`).
pub fn button(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    caption: &str,
    kind: ButtonKind,
) -> Entity {
    let menu = kind == ButtonKind::Menu;
    let (bg, border) = idle_colors(kind);
    let mut entity = parent.spawn((
        Button,
        Hovered::default(),
        BackgroundColor(bg),
        BorderColor::all(border),
        Node {
            min_width: if menu { px(MENU_WIDTH) } else { Val::Auto },
            height: px(if menu { 52.0 } else { ROW }),
            align_items: AlignItems::Center,
            justify_content: if menu {
                JustifyContent::Start
            } else {
                JustifyContent::Center
            },
            padding: UiRect::horizontal(px(SPACE[3])),
            column_gap: px(SPACE[1]),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(RADIUS)),
            ..default()
        },
    ));
    let id = entity.id();
    entity.with_children(|p| {
        let marker = menu.then(|| {
            p.spawn((label(theme, Role::Action, "*", GOLD), Visibility::Hidden))
                .id()
        });
        let role = if menu { Role::Action } else { Role::Body };
        let text_id = p.spawn(label(theme, role, caption, IVORY)).id();
        p.commands().entity(id).insert(Parts {
            kind,
            label: text_id,
            marker,
        });
    });
    id
}

/// Compact button variant for the table's floating action bar.
pub fn compact_button(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    caption: &str,
    kind: ButtonKind,
) -> Entity {
    let id = button(parent, theme, caption, kind);
    parent.commands().entity(id).insert(Node {
        height: px(36.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        padding: UiRect::horizontal(px(SPACE[2])),
        border: UiRect::all(px(1.5)),
        border_radius: BorderRadius::all(px(RADIUS)),
        ..default()
    });
    id
}

/// Plugin that registers [`Theme`], [`InputFocus`], and the button visual-state sync system.
pub struct Controls;

impl Plugin for Controls {
    fn build(&self, app: &mut App) {
        app.init_resource::<Theme>()
            .init_resource::<InputFocus>()
            .add_systems(PostUpdate, paint.before(bevy::ui::UiSystems::Prepare));
    }
}

type Buttons<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Parts,
        &'static Hovered,
        Has<Pressed>,
        Has<InteractionDisabled>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;

fn idle_colors(kind: ButtonKind) -> (Color, Color) {
    match kind {
        ButtonKind::Menu => (WALNUT, TRIM),
        ButtonKind::Primary => (WALNUT_RAISED, GOLD),
        ButtonKind::Neutral => (WALNUT, TRIM),
        ButtonKind::Call => (CALL_BG, JADE),
        ButtonKind::Danger => (DANGER_BG, VERMILION),
    }
}

fn paint(
    focus: Res<InputFocus>,
    mut buttons: Buttons,
    mut labels: Query<&mut TextColor>,
    mut markers: Query<&mut Visibility>,
) {
    for (id, parts, hover, pressed, disabled, mut bg, mut border) in &mut buttons {
        let focused = focus.get() == Some(id) && !disabled;
        let hovered = hover.get() && !disabled;
        let (idle_bg, idle_border) = idle_colors(parts.kind);

        let fill = if disabled {
            WALNUT
        } else if pressed {
            WALNUT_PRESS
        } else if focused {
            match parts.kind {
                ButtonKind::Call => CALL_BG,
                ButtonKind::Danger => DANGER_BG,
                _ => WALNUT_RAISED,
            }
        } else if hovered {
            match parts.kind {
                ButtonKind::Call => CALL_BG,
                ButtonKind::Danger => DANGER_BG,
                _ => WALNUT_HOVER,
            }
        } else {
            idle_bg
        };

        let edge = if disabled {
            TRIM
        } else if focused || hovered {
            GOLD
        } else {
            idle_border
        };

        let ink = if disabled {
            QUIET
        } else if focused || parts.kind == ButtonKind::Primary {
            GOLD
        } else if hovered {
            IVORY
        } else if parts.kind == ButtonKind::Neutral {
            MIST
        } else {
            IVORY
        };

        bg.set_if_neq(BackgroundColor(fill));
        border.set_if_neq(BorderColor::all(edge));
        if let Ok(mut text_color) = labels.get_mut(parts.label) {
            text_color.set_if_neq(TextColor(ink));
        }
        if let Some(marker) = parts.marker
            && let Ok(mut vis) = markers.get_mut(marker)
        {
            vis.set_if_neq(if focused {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}
