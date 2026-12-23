//! Playable Table Bevy view: builds the Traditional Riichi Parlour tabletop, 4 seats with
//! custom portrait slots, center compass, rivers, melds, clickable SVG hand, floating
//! action bar, and Pause / Hand Result / Match Over overlays strictly from [`TableVm`].

use bevy::prelude::*;
use rrmj_bevy_infra::live2d::Live2dStage;
use rrmj_bevy_infra::media::TableMedia;
use rrmj_bevy_ui::atoms::button::{ButtonKind, button, compact_button};
use rrmj_bevy_ui::atoms::meter::wall_meter;
use rrmj_bevy_ui::atoms::text::label;
use rrmj_bevy_ui::atoms::tile::{TileState, tile_card};
use rrmj_bevy_ui::molecules::callout_cutin::{CalloutCutinProps, callout_cutin};
use rrmj_bevy_ui::molecules::character_stage::{
    CharacterStageLayout, CharacterStageProps, character_stage,
};
use rrmj_bevy_ui::molecules::dialog::dialog;
use rrmj_bevy_ui::tokens::metrics::{
    CHARACTER_STAGE, CHARACTER_STAGE_ACROSS, CHARACTER_STAGE_HUMAN, PANEL_RADIUS, SPACE, TILE_DORA,
    TILE_HAND, TILE_RIVER,
};
use rrmj_bevy_ui::tokens::palette::{
    FELT, FELT_CENTER, GOLD, IVORY, MIST, TRIM, WALNUT, WALNUT_RAISED,
};
use rrmj_bevy_ui::tokens::typography::{Role, Theme};
use rrmj_i18n::t;

use super::view_model::{self, CenterVm, MeldVm, SeatVm, TableVm, TileVm};
use super::{TableAction, TableOverlay, TableRoot, TableState};
use crate::screens::{ActiveMatch, clean_glyphs};
use crate::settings::Settings;

/// Marker on the transient full-screen callout cut-in overlay entity.
#[derive(Component)]
pub struct CutinRoot;

/// Tracks the last rendered [`TableState::revision`].
#[derive(Default)]
pub struct DrawnTableRevision(pub u64);

/// Animates the full-screen callout cut-in overlay at full framerate without rebuilding
/// the underlying table UI.
#[allow(clippy::too_many_arguments)]
pub fn sync_cutin(
    mut commands: Commands,
    active: Res<ActiveMatch>,
    table: Res<TableState>,
    settings: Res<Settings>,
    theme: Res<Theme>,
    media: Res<TableMedia>,
    live2d: Res<Live2dStage>,
    existing: Query<Entity, With<CutinRoot>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    let Some(cutin) = table.active_cutin.as_ref() else {
        return;
    };
    let progress = if cutin.duration > 0.0 {
        (cutin.elapsed / cutin.duration).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let portrait = live2d.seat_image(cutin.seat).or_else(|| {
        let session = active.session.as_ref()?;
        let dealer = session.game().dealer();
        let wind = match (cutin.seat + 4 - dealer) % 4 {
            0 => "east",
            1 => "south",
            2 => "west",
            _ => "north",
        };
        media.seat_portrait(wind, cutin.seat == session.human_seat())
    });
    let props = CalloutCutinProps {
        kind: cutin.kind,
        seat_name: clean_glyphs(&cutin.seat_name),
        phrase: clean_glyphs(&cutin.phrase),
        wordmark: media.callout(cutin.kind.asset_key()),
        character: portrait,
        progress,
        reduced_motion: settings.reduced_motion,
    };
    let id = callout_cutin(&mut commands, &theme, &props);
    commands.entity(id).insert(CutinRoot);
}

/// Rebuilds the Table UI whenever [`TableState::revision`] changes.
#[allow(clippy::too_many_arguments)]
pub fn sync(
    mut commands: Commands,
    active: Res<ActiveMatch>,
    table: Res<TableState>,
    theme: Res<Theme>,
    media: Res<TableMedia>,
    live2d: Res<Live2dStage>,
    roots: Query<Entity, With<TableRoot>>,
    mut last: Local<DrawnTableRevision>,
) {
    if last.0 == table.revision && !roots.is_empty() {
        return;
    }
    let Some(session) = active.session.as_ref() else {
        return;
    };
    last.0 = table.revision;
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    let vm = view_model::build(session, &table);

    commands
        .spawn((
            TableRoot,
            Node {
                width: percent(100.0),
                height: percent(100.0),
                padding: UiRect::all(px(SPACE[2])),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(FELT),
        ))
        .with_children(|root| {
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
            // Inner parlour rail
            root.spawn((
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::all(px(SPACE[2])),
                    border: UiRect::all(px(2.0)),
                    border_radius: BorderRadius::all(px(14.0)),
                    ..default()
                },
                BorderColor::all(TRIM),
            ))
            .with_children(|rail| {
                // 1. Across (Top) seat character stage + river & melds
                draw_across(rail, &theme, &media, &live2d, &vm);

                // 2. Middle row: Left seat & river | Center compass | Right river & seat
                rail.spawn(Node {
                    width: percent(100.0),
                    flex_grow: 1.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(SPACE[2]),
                    ..default()
                })
                .with_children(|mid| {
                    draw_side_seat(mid, &theme, &media, &live2d, &vm.seats[3], &vm, true);
                    draw_center(mid, &theme, &media, &vm.center);
                    draw_side_seat(mid, &theme, &media, &live2d, &vm.seats[1], &vm, false);
                });

                // 3. Bottom area: Large Human Live2D stage on the left, paired with
                //    Human river, action bar, and 14-tile hand + melds on the right.
                rail.spawn(Node {
                    width: percent(100.0),
                    align_items: AlignItems::FlexEnd,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(SPACE[2]),
                    ..default()
                })
                .with_children(|bottom| {
                    draw_seat_stage(
                        bottom,
                        &theme,
                        &media,
                        &live2d,
                        &vm.seats[0],
                        &vm,
                        CHARACTER_STAGE_HUMAN,
                        (76.0, 76.0),
                        CharacterStageLayout::HorizontalLeft,
                    );
                    bottom
                        .spawn(Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(SPACE[1]),
                            ..default()
                        })
                        .with_children(|right_col| {
                            draw_river_row(right_col, &theme, &media, &vm.seats[0].river, 12);
                            draw_action_bar(right_col, &theme, &vm);
                            right_col
                                .spawn(Node {
                                    width: percent(100.0),
                                    min_height: px(TILE_HAND.1 + 12.0),
                                    align_items: AlignItems::FlexEnd,
                                    justify_content: JustifyContent::Center,
                                    column_gap: px(SPACE[0]),
                                    ..default()
                                })
                                .with_children(|hand_row| {
                                    for tile in &vm.own_hand {
                                        let id = tile_card(
                                            hand_row,
                                            &theme,
                                            media.tile(&tile.id),
                                            &tile.fallback,
                                            TILE_HAND,
                                            TileState {
                                                selected: tile.selected,
                                                dora: tile.dora,
                                                red: tile.red,
                                                recent: tile.recent,
                                                drawn_gap: tile.drawn_gap,
                                                interactive: tile.action.is_some(),
                                            },
                                        );
                                        if let Some(action) = tile.action {
                                            hand_row.commands().entity(id).insert(action);
                                        }
                                    }
                                    if !vm.seats[0].melds.is_empty() {
                                        hand_row
                                            .spawn(Node {
                                                margin: UiRect::left(px(SPACE[2])),
                                                column_gap: px(SPACE[1]),
                                                align_items: AlignItems::FlexEnd,
                                                ..default()
                                            })
                                            .with_children(|melds| {
                                                draw_melds(
                                                    melds,
                                                    &theme,
                                                    &media,
                                                    &vm.seats[0].melds,
                                                );
                                            });
                                    }
                                });
                        });
                });

                // 4. Status & event line
                rail.spawn(Node {
                    width: percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|bar| {
                    bar.spawn(label(&theme, Role::Note, &vm.status, MIST));
                    bar.spawn(label(&theme, Role::Note, &vm.message, GOLD));
                });
            });

            // 7. Active modal overlay (Pause, Hand Result, Match Over)
            match &vm.overlay {
                TableOverlay::None => {}
                TableOverlay::Pause => draw_pause_overlay(root, &theme, &vm.message),
                TableOverlay::HandResult(summary) => {
                    draw_hand_result_overlay(root, &theme, summary);
                }
                TableOverlay::MatchOver(standings) => {
                    draw_match_over_overlay(root, &theme, standings);
                }
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_seat_stage(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    media: &TableMedia,
    live2d: &Live2dStage,
    seat: &SeatVm,
    vm: &TableVm,
    live2d_size: (f32, f32),
    static_size: (f32, f32),
    layout: CharacterStageLayout,
) {
    let live2d_img = live2d.seat_image(seat.seat_index);
    let stage_size = if live2d_img.is_some() {
        live2d_size
    } else {
        static_size
    };
    let portrait = live2d_img.or_else(|| media.seat_portrait(seat.wind_key, seat.is_human));
    let props = CharacterStageProps {
        name: seat.name.clone(),
        wind_short: seat.wind_short.to_owned(),
        score: seat.score.clone(),
        portrait,
        stage_size,
        dealer: seat.dealer,
        riichi: seat.riichi,
        furiten: seat.furiten,
        active: seat.active,
        dealer_label: vm.dealer_badge.clone(),
        riichi_label: vm.riichi_badge.clone(),
        furiten_label: vm.furiten_badge.clone(),
        speech: seat.speech.clone(),
        layout,
    };
    character_stage(parent, theme, &props);
}

fn draw_across(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    media: &TableMedia,
    live2d: &Live2dStage,
    vm: &TableVm,
) {
    let across = &vm.seats[2];
    parent
        .spawn(Node {
            width: percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(SPACE[3]),
            ..default()
        })
        .with_children(|row| {
            draw_seat_stage(
                row,
                theme,
                media,
                live2d,
                across,
                vm,
                CHARACTER_STAGE_ACROSS,
                (64.0, 64.0),
                CharacterStageLayout::HorizontalLeft,
            );
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(SPACE[0]),
                ..default()
            })
            .with_children(|col| {
                draw_river_row(col, theme, media, &across.river, 12);
                if !across.melds.is_empty() {
                    col.spawn(Node {
                        column_gap: px(SPACE[1]),
                        ..default()
                    })
                    .with_children(|melds| {
                        draw_melds(melds, theme, media, &across.melds);
                    });
                }
            });
        });
}

fn draw_side_seat(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    media: &TableMedia,
    live2d: &Live2dStage,
    seat: &SeatVm,
    vm: &TableVm,
    left_side: bool,
) {
    parent
        .spawn(Node {
            width: px(444.0),
            align_items: AlignItems::Center,
            justify_content: if left_side {
                JustifyContent::FlexStart
            } else {
                JustifyContent::FlexEnd
            },
            column_gap: px(SPACE[2]),
            ..default()
        })
        .with_children(|row| {
            let spawn_tiles = |p: &mut ChildSpawnerCommands| {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: if left_side {
                        AlignItems::FlexStart
                    } else {
                        AlignItems::FlexEnd
                    },
                    row_gap: px(SPACE[1]),
                    max_width: px(252.0),
                    ..default()
                })
                .with_children(|col| {
                    draw_river_row(col, theme, media, &seat.river, 6);
                    if !seat.melds.is_empty() {
                        col.spawn(Node {
                            column_gap: px(SPACE[1]),
                            ..default()
                        })
                        .with_children(|melds| {
                            draw_melds(melds, theme, media, &seat.melds);
                        });
                    }
                });
            };

            if left_side {
                draw_seat_stage(
                    row,
                    theme,
                    media,
                    live2d,
                    seat,
                    vm,
                    CHARACTER_STAGE,
                    (72.0, 72.0),
                    CharacterStageLayout::Stacked,
                );
                spawn_tiles(row);
            } else {
                spawn_tiles(row);
                draw_seat_stage(
                    row,
                    theme,
                    media,
                    live2d,
                    seat,
                    vm,
                    CHARACTER_STAGE,
                    (72.0, 72.0),
                    CharacterStageLayout::Stacked,
                );
            }
        });
}

fn draw_river_row(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    media: &TableMedia,
    river: &[TileVm],
    max_visible: usize,
) {
    let start = river.len().saturating_sub(max_visible);
    parent
        .spawn(Node {
            min_height: px(TILE_RIVER.1),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(3.0),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|row| {
            for tile in &river[start..] {
                tile_card(
                    row,
                    theme,
                    media.tile(&tile.id),
                    &tile.fallback,
                    TILE_RIVER,
                    TileState {
                        dora: tile.dora,
                        red: tile.red,
                        recent: tile.recent,
                        ..TileState::default()
                    },
                );
            }
        });
}

fn draw_melds(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    media: &TableMedia,
    melds: &[MeldVm],
) {
    for meld in melds {
        parent
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(2.0),
                    padding: UiRect::all(px(3.0)),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(5.0)),
                    ..default()
                },
                BackgroundColor(WALNUT.with_alpha(0.75)),
                BorderColor::all(TRIM),
                Pickable::IGNORE,
            ))
            .with_children(|group| {
                for tile in &meld.tiles {
                    tile_card(
                        group,
                        theme,
                        media.tile(&tile.id),
                        &tile.fallback,
                        (28.0, 38.0),
                        TileState {
                            dora: tile.dora,
                            red: tile.red,
                            ..TileState::default()
                        },
                    );
                }
            });
    }
}

fn draw_center(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    media: &TableMedia,
    center: &CenterVm,
) {
    parent
        .spawn((
            Node {
                width: px(320.0),
                padding: UiRect::all(px(SPACE[3])),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(SPACE[1]),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                ..default()
            },
            BackgroundColor(FELT_CENTER),
            BorderColor::all(TRIM),
            Pickable::IGNORE,
        ))
        .with_children(|well| {
            well.spawn(label(theme, Role::Action, &center.round_label, IVORY));
            well.spawn(Node {
                column_gap: px(SPACE[3]),
                ..default()
            })
            .with_children(|info| {
                info.spawn(label(theme, Role::Score, &center.wall_label, GOLD));
                if let Some(sticks) = &center.sticks_label {
                    info.spawn(label(theme, Role::Note, sticks, GOLD));
                }
            });
            wall_meter(well, 260.0, f32::from(center.wall_fraction_pct) / 100.0);
            well.spawn(label(theme, Role::Label, &center.dora_title, MIST));
            well.spawn(Node {
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|dora_row| {
                for i in 0..5 {
                    if let Some(tile) = center.dora_indicators.get(i) {
                        tile_card(
                            dora_row,
                            theme,
                            media.tile(&tile.id),
                            &tile.fallback,
                            TILE_DORA,
                            TileState {
                                red: tile.red,
                                ..TileState::default()
                            },
                        );
                    } else {
                        tile_card(
                            dora_row,
                            theme,
                            media.tile_back(),
                            "##",
                            TILE_DORA,
                            TileState::default(),
                        );
                    }
                }
            });
        });
}

fn draw_action_bar(parent: &mut ChildSpawnerCommands, theme: &Theme, vm: &TableVm) {
    parent
        .spawn((
            Node {
                width: percent(100.0),
                height: px(46.0),
                padding: UiRect::horizontal(px(SPACE[3])),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(SPACE[2]),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                ..default()
            },
            BackgroundColor(WALNUT),
            BorderColor::all(TRIM),
        ))
        .with_children(|bar| {
            let timer_text = vm.timer.as_deref().unwrap_or("");
            bar.spawn(label(theme, Role::Score, timer_text, GOLD));
            bar.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(SPACE[1]),
                ..default()
            })
            .with_children(|btns| {
                for act in &vm.actions {
                    let id = compact_button(btns, theme, &act.label, act.kind);
                    btns.commands().entity(id).insert(act.action);
                }
            });
        });
}

fn draw_pause_overlay(parent: &mut ChildSpawnerCommands, theme: &Theme, message: &str) {
    dialog(parent, theme, t!("pause-title"), 460.0, false, |body| {
        if !message.is_empty() {
            body.spawn(label(theme, Role::Note, message, GOLD));
        }
        let entries = [
            (t!("pause-resume"), ButtonKind::Primary, TableAction::Resume),
            (
                t!("bevy-save-now"),
                ButtonKind::Neutral,
                TableAction::SaveNow,
            ),
            (
                t!("pause-main-menu"),
                ButtonKind::Neutral,
                TableAction::ReturnToMenu,
            ),
            (t!("pause-quit"), ButtonKind::Danger, TableAction::Quit),
        ];
        for (caption, kind, action) in entries {
            let id = button(body, theme, caption, kind);
            body.commands().entity(id).insert(action);
        }
    });
}

fn draw_hand_result_overlay(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    summary: &rrmj_app::text::HandResultSummary,
) {
    dialog(parent, theme, &summary.title, 640.0, true, |body| {
        for line in summary.lines.iter().take(12) {
            body.spawn((
                Node {
                    width: percent(100.0),
                    padding: UiRect::axes(px(SPACE[2]), px(SPACE[0])),
                    border_radius: BorderRadius::all(px(4.0)),
                    ..default()
                },
                BackgroundColor(WALNUT_RAISED),
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn(label(
                    theme,
                    Role::Body,
                    crate::screens::clean_glyphs(line),
                    IVORY,
                ));
            });
        }
        body.spawn(Node {
            width: percent(100.0),
            justify_content: JustifyContent::End,
            margin: UiRect::top(px(SPACE[2])),
            ..default()
        })
        .with_children(|foot| {
            let id = button(foot, theme, t!("bevy-continue"), ButtonKind::Primary);
            foot.commands()
                .entity(id)
                .insert(TableAction::ContinueAfterHand);
        });
    });
}

fn draw_match_over_overlay(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    standings: &[rrmj_app::text::Standing],
) {
    dialog(parent, theme, t!("match-over-title"), 560.0, true, |body| {
        for standing in standings {
            let text = t!(
                "match-over-place",
                place = standing.place,
                seat = standing.name.as_str(),
                score = standing.score
            );
            body.spawn((
                Node {
                    width: percent(100.0),
                    padding: UiRect::axes(px(SPACE[3]), px(SPACE[1])),
                    border_radius: BorderRadius::all(px(6.0)),
                    ..default()
                },
                BackgroundColor(WALNUT_RAISED),
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn(label(
                    theme,
                    Role::Action,
                    text,
                    if standing.place == 1 { GOLD } else { IVORY },
                ));
            });
        }
        body.spawn(Node {
            width: percent(100.0),
            justify_content: JustifyContent::End,
            margin: UiRect::top(px(SPACE[2])),
            ..default()
        })
        .with_children(|foot| {
            let id = button(foot, theme, t!("pause-main-menu"), ButtonKind::Primary);
            foot.commands().entity(id).insert(TableAction::ReturnToMenu);
        });
    });
}
