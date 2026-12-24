//! Menu screen Bevy view: builds the Traditional Riichi Parlour landing screen and modal
//! dialogs strictly from [`MenuVm`] and `rrmj-bevy-ui`.

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use rrmj_bevy_infra::live2d::Live2dStage;
use rrmj_bevy_infra::media::TableMedia;
use rrmj_bevy_ui::atoms::button::{ButtonKind, button};
use rrmj_bevy_ui::atoms::text::label;
use rrmj_bevy_ui::atoms::tile::{TileState, tile_card};
use rrmj_bevy_ui::molecules::dialog::dialog;
use rrmj_bevy_ui::molecules::form_row::form_row;
use rrmj_bevy_ui::tokens::metrics::{PANEL_RADIUS, SPACE, TILE_HAND};
use rrmj_bevy_ui::tokens::palette::{
    FELT, FELT_CENTER, GOLD, IVORY, MIST, QUIET, TRIM, VERMILION, WALNUT, WALNUT_RAISED,
};
use rrmj_bevy_ui::tokens::typography::{Role, Theme};
use rrmj_i18n::t;

use super::view_model::{self, MenuVm};
use super::{MenuAction, MenuPage, MenuRoot, MenuState, MenuTargets};
use crate::settings::Settings;

/// Tracks the last rendered [`MenuState::revision`] so the UI tree rebuilds only on change.
#[derive(Default)]
pub struct DrawnRevision(pub u64);

/// Rebuilds the Menu UI whenever [`MenuState::revision`] advances.
#[allow(clippy::too_many_arguments)]
pub fn sync(
    mut commands: Commands,
    menu: Res<MenuState>,
    settings: Res<Settings>,
    theme: Res<Theme>,
    media: Res<TableMedia>,
    live2d: Res<Live2dStage>,
    roots: Query<Entity, With<MenuRoot>>,
    mut targets: ResMut<MenuTargets>,
    mut focus: ResMut<InputFocus>,
    mut last: Local<DrawnRevision>,
) {
    if last.0 == menu.revision && !roots.is_empty() {
        return;
    }
    last.0 = menu.revision;
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    let vm = view_model::build(&menu, &settings, media.pack_name());
    let mut focus_list = Vec::new();

    commands
        .spawn((
            MenuRoot,
            Node {
                width: percent(100.0),
                height: percent(100.0),
                padding: UiRect::all(px(SPACE[4])),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(FELT),
        ))
        .with_children(|root| {
            // Optional custom pack background image behind the menu
            if let Some(bg) = media.table_background() {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    ImageNode::new(bg),
                    Pickable::IGNORE,
                ));
            }
            draw_home_frame(root, &theme, &media, &live2d, &vm, &mut focus_list);
            match vm.page {
                MenuPage::Home => {}
                MenuPage::NewGame => {
                    focus_list.clear();
                    draw_new_game(root, &theme, &vm, menu.selected, &mut focus_list);
                }
                MenuPage::Saves => {
                    focus_list.clear();
                    draw_saves(root, &theme, &vm, &mut focus_list);
                }
                MenuPage::Settings => {
                    focus_list.clear();
                    draw_settings(root, &theme, &vm, menu.selected, &mut focus_list);
                }
            }
        });

    let chosen = focus_list
        .get(menu.selected)
        .or_else(|| focus_list.first())
        .copied();
    targets.0 = focus_list;
    if let Some(id) = chosen {
        focus.set(id, FocusCause::Navigated);
    }
}

fn draw_home_frame(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    media: &TableMedia,
    live2d: &Live2dStage,
    vm: &MenuVm,
    targets: &mut Vec<Entity>,
) {
    parent
        .spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(px(SPACE[5])),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::all(px(14.0)),
                ..default()
            },
            BackgroundColor(FELT_CENTER.with_alpha(0.55)),
            BorderColor::all(TRIM),
        ))
        .with_children(|frame| {
            // Top body: Left menu rail + Right parlour showcase
            frame
                .spawn(Node {
                    width: percent(100.0),
                    flex_grow: 1.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(SPACE[6]),
                    ..default()
                })
                .with_children(|row| {
                    // Left column: Title + buttons
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(SPACE[3]),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn(label(theme, Role::Label, "RIICHI MAHJONG", GOLD));
                        left.spawn(label(theme, Role::Title, "rrmj", IVORY));
                        left.spawn(label(theme, Role::Body, &vm.subtitle, MIST));

                        left.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(SPACE[2]),
                            margin: UiRect::top(px(SPACE[4])),
                            ..default()
                        })
                        .with_children(|col| {
                            for (caption, action) in &vm.home_items {
                                let id = button(col, theme, caption, ButtonKind::Menu);
                                col.commands().entity(id).insert(*action);
                                targets.push(id);
                            }
                        });
                    });

                    // Right column: Parlour showcase card with SVG hand & host avatar slot
                    row.spawn((
                        Node {
                            width: px(580.0),
                            height: px(420.0),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::all(px(SPACE[4])),
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                            ..default()
                        },
                        BackgroundColor(WALNUT.with_alpha(0.86)),
                        BorderColor::all(TRIM),
                        Pickable::IGNORE,
                    ))
                    .with_children(|card| {
                        card.spawn(label(theme, Role::Label, &vm.showcase_heading, GOLD));

                        card.spawn(Node {
                            width: percent(100.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(SPACE[3]),
                            ..default()
                        })
                        .with_children(|mid| {
                            // Sample SVG riichi hand fan
                            mid.spawn(Node {
                                align_items: AlignItems::FlexEnd,
                                column_gap: px(SPACE[1]),
                                ..default()
                            })
                            .with_children(|hand| {
                                for (i, id) in vm.showcase_tiles.iter().enumerate() {
                                    let _ = tile_card(
                                        hand,
                                        theme,
                                        media.tile(id),
                                        id,
                                        TILE_HAND,
                                        TileState {
                                            selected: i == vm.showcase_tiles.len() - 1,
                                            red: id.ends_with('r'),
                                            ..TileState::default()
                                        },
                                    );
                                }
                            });

                            // Optional custom pack host Live2D character or static portrait slot
                            let host_image = live2d.host_image().or_else(|| media.host_portrait());
                            let portrait_pad = if host_image.is_some() { 0.0 } else { SPACE[2] };
                            let mut portrait = mid.spawn((
                                Node {
                                    width: px(176.0),
                                    height: px(224.0),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    padding: UiRect::all(px(portrait_pad)),
                                    row_gap: px(SPACE[2]),
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(WALNUT_RAISED),
                                BorderColor::all(GOLD),
                                Pickable::IGNORE,
                            ));
                            if let Some(host) = host_image {
                                portrait.with_children(|slot| {
                                    slot.spawn((
                                        Node {
                                            width: percent(100.0),
                                            height: percent(100.0),
                                            ..default()
                                        },
                                        ImageNode::new(host),
                                        Pickable::IGNORE,
                                    ));
                                });
                            } else {
                                portrait.with_children(|slot| {
                                    if let Some(emblem) = media.seat_portrait("east", false) {
                                        slot.spawn((
                                            Node {
                                                width: px(96.0),
                                                height: px(96.0),
                                                ..default()
                                            },
                                            ImageNode::new(emblem),
                                            Pickable::IGNORE,
                                        ));
                                    }
                                    slot.spawn((
                                        label(theme, Role::Label, &vm.avatar_hint, MIST),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                });
                            }
                        });

                        card.spawn(label(theme, Role::Note, &vm.showcase_caption, MIST));
                    });
                });

            // Footer hints + notice
            frame
                .spawn(Node {
                    width: percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|footer| {
                    footer.spawn(label(theme, Role::Note, &vm.hints, QUIET));
                    if !vm.notice.is_empty() {
                        footer.spawn(label(theme, Role::Note, &vm.notice, VERMILION));
                    } else {
                        footer.spawn(label(theme, Role::Note, rrmj_core::VERSION, QUIET));
                    }
                });
        });
}

fn draw_new_game(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    vm: &MenuVm,
    selected: usize,
    targets: &mut Vec<Entity>,
) {
    dialog(parent, theme, &vm.dialog_title, 660.0, false, |body| {
        for (seat_label, role) in &vm.setup_seats {
            form_row(body, theme, seat_label, role, false, false);
        }
        for (i, (key, value, action)) in vm.setup_fields.iter().enumerate() {
            let id = form_row(body, theme, key, value, true, selected == i);
            body.commands().entity(id).insert(*action);
            targets.push(id);
        }
        body.spawn(Node {
            width: percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            margin: UiRect::top(px(SPACE[2])),
            ..default()
        })
        .with_children(|foot| {
            let back = button(foot, theme, &vm.back_label, ButtonKind::Neutral);
            foot.commands().entity(back).insert(MenuAction::Back);
            let start = button(foot, theme, &vm.start_label, ButtonKind::Primary);
            foot.commands().entity(start).insert(MenuAction::StartMatch);
            // Put Start before Back in focus list so index 4 lands right on Start match.
            targets.push(start);
            targets.push(back);
        });
    });
}

fn draw_saves(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    vm: &MenuVm,
    targets: &mut Vec<Entity>,
) {
    dialog(parent, theme, &vm.dialog_title, 660.0, false, |body| {
        if vm.save_rows.is_empty() {
            body.spawn(label(theme, Role::Body, &vm.empty_saves, IVORY));
            body.spawn(label(theme, Role::Note, &vm.empty_saves_hint, MIST));
        } else {
            for (title, detail, action) in &vm.save_rows {
                let caption = format!("{} | {title} ({detail})", t!("bevy-resume-load"));
                let id = button(body, theme, &caption, ButtonKind::Neutral);
                body.commands().entity(id).insert(*action);
                targets.push(id);
            }
        }
        body.spawn(Node {
            width: percent(100.0),
            justify_content: JustifyContent::End,
            margin: UiRect::top(px(SPACE[2])),
            ..default()
        })
        .with_children(|foot| {
            let back = button(foot, theme, &vm.back_label, ButtonKind::Neutral);
            foot.commands().entity(back).insert(MenuAction::Back);
            targets.push(back);
        });
    });
}

fn draw_settings(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    vm: &MenuVm,
    selected: usize,
    targets: &mut Vec<Entity>,
) {
    dialog(parent, theme, &vm.dialog_title, 660.0, false, |body| {
        for (i, (key, value, action)) in vm.setting_rows.iter().enumerate() {
            let id = form_row(body, theme, key, value, true, selected == i);
            body.commands().entity(id).insert(*action);
            targets.push(id);
        }
        if !vm.notice.is_empty() {
            body.spawn(label(theme, Role::Note, &vm.notice, VERMILION));
        }
        body.spawn(Node {
            width: percent(100.0),
            justify_content: JustifyContent::End,
            margin: UiRect::top(px(SPACE[2])),
            ..default()
        })
        .with_children(|foot| {
            let back = button(foot, theme, &vm.back_label, ButtonKind::Primary);
            foot.commands().entity(back).insert(MenuAction::Back);
            targets.push(back);
        });
    });
}
