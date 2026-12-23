//! Framed Live2D / portrait character stage molecule paired with a seat nameplate and
//! optional floating callout [`speech_bubble`].

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::atoms::badge::{BadgeTone, badge};
use crate::atoms::speech_bubble::{SpeechTone, speech_bubble};
use crate::atoms::text::label;
use crate::tokens::metrics::{CHARACTER_STAGE, PANEL_RADIUS, SPACE};
use crate::tokens::palette::{GOLD, IVORY, TRIM, WALNUT, WALNUT_RAISED};
use crate::tokens::typography::{Role, Theme};

/// Arrangement of the framed portrait stage relative to the seat's nameplate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CharacterStageLayout {
    /// Horizontal card: portrait frame on the left, nameplate and badges on the right.
    #[default]
    HorizontalLeft,
    /// Horizontal card: nameplate on the left, portrait frame on the right.
    HorizontalRight,
    /// Compact vertical column: portrait frame above nameplate (fits narrow left/right rails).
    Stacked,
}

/// Plain values describing one player's Live2D / portrait character stage (no domain types).
#[derive(Clone)]
pub struct CharacterStageProps {
    /// Formatted seat label (e.g. `"East (You)"`).
    pub name: String,
    /// Fallback wind text shown inside the portrait stage when no image is loaded.
    pub wind_short: String,
    /// Formatted score text (e.g. `"25,000"`).
    pub score: String,
    /// Live2D texture handle, custom static portrait, or default wind crest.
    pub portrait: Option<Handle<Image>>,
    /// Custom portrait window dimensions (`width`, `height`), defaulting to [`CHARACTER_STAGE`].
    pub stage_size: (f32, f32),
    /// Whether this seat is the dealer.
    pub dealer: bool,
    /// Whether this seat has declared riichi.
    pub riichi: bool,
    /// Whether this seat is in furiten.
    pub furiten: bool,
    /// Whether it is currently this seat's turn (gold frame highlight).
    pub active: bool,
    /// Localized dealer badge text.
    pub dealer_label: String,
    /// Localized riichi badge text.
    pub riichi_label: String,
    /// Localized furiten badge text.
    pub furiten_label: String,
    /// Optional active callout bubble `(phrase, tone)` displayed beside the character.
    pub speech: Option<(String, SpeechTone)>,
    /// Arrangement of portrait stage vs nameplate.
    pub layout: CharacterStageLayout,
}

impl Default for CharacterStageProps {
    fn default() -> Self {
        Self {
            name: String::new(),
            wind_short: String::new(),
            score: String::new(),
            portrait: None,
            stage_size: CHARACTER_STAGE,
            dealer: false,
            riichi: false,
            furiten: false,
            active: false,
            dealer_label: String::new(),
            riichi_label: String::new(),
            furiten_label: String::new(),
            speech: None,
            layout: CharacterStageLayout::HorizontalLeft,
        }
    }
}

/// Spawns a framed Live2D character stage + seat nameplate + optional speech bubble,
/// returning its root entity.
pub fn character_stage(
    parent: &mut ChildSpawnerCommands,
    theme: &Theme,
    props: &CharacterStageProps,
) -> Entity {
    let flex_direction = match props.layout {
        CharacterStageLayout::Stacked => FlexDirection::Column,
        CharacterStageLayout::HorizontalLeft | CharacterStageLayout::HorizontalRight => {
            FlexDirection::Row
        }
    };
    let (stage_w, stage_h) = props.stage_size;

    parent
        .spawn((
            Node {
                flex_direction,
                align_items: AlignItems::Center,
                column_gap: px(SPACE[1]),
                row_gap: px(SPACE[0]),
                padding: UiRect::all(px(SPACE[1])),
                border: UiRect::all(px(if props.active { 2.0 } else { 1.0 })),
                border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                ..default()
            },
            BackgroundColor(WALNUT),
            BorderColor::all(if props.active { GOLD } else { TRIM }),
            Pickable::IGNORE,
        ))
        .with_children(|card| {
            let spawn_portrait = |parent: &mut ChildSpawnerCommands| {
                parent
                    .spawn((
                        Node {
                            width: px(stage_w),
                            height: px(stage_h),
                            flex_shrink: 0.0,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(px(if props.active { 2.0 } else { 1.5 })),
                            border_radius: BorderRadius::all(px(PANEL_RADIUS - 2.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(WALNUT_RAISED),
                        BorderColor::all(if props.active || props.dealer {
                            GOLD
                        } else {
                            TRIM
                        }),
                        Pickable::IGNORE,
                    ))
                    .with_children(|frame| {
                        if let Some(handle) = &props.portrait {
                            frame.spawn((
                                Node {
                                    width: percent(100.0),
                                    height: percent(100.0),
                                    ..default()
                                },
                                ImageNode::new(handle.clone()),
                                Pickable::IGNORE,
                            ));
                        } else {
                            frame.spawn(label(
                                theme,
                                Role::Heading,
                                &props.wind_short,
                                if props.dealer { GOLD } else { IVORY },
                            ));
                        }

                        if let Some((phrase, tone)) = &props.speech
                            && !phrase.is_empty()
                        {
                            frame
                                .spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        bottom: px(SPACE[0]),
                                        left: px(SPACE[0]),
                                        right: px(SPACE[0]),
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    Pickable::IGNORE,
                                ))
                                .with_children(|slot| {
                                    speech_bubble(slot, theme, phrase, *tone);
                                });
                        }
                    });
            };

            let spawn_info = |parent: &mut ChildSpawnerCommands| {
                parent
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: if props.layout == CharacterStageLayout::Stacked {
                                AlignItems::Center
                            } else {
                                AlignItems::FlexStart
                            },
                            row_gap: px(2.0),
                            min_width: px(if props.layout == CharacterStageLayout::Stacked {
                                stage_w
                            } else {
                                126.0
                            }),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|col| {
                        col.spawn(label(theme, Role::Note, &props.name, IVORY));
                        col.spawn(label(theme, Role::Score, &props.score, GOLD));
                        if props.dealer || props.riichi || props.furiten {
                            col.spawn((
                                Node {
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: px(SPACE[0]),
                                    row_gap: px(2.0),
                                    justify_content: if props.layout
                                        == CharacterStageLayout::Stacked
                                    {
                                        JustifyContent::Center
                                    } else {
                                        JustifyContent::FlexStart
                                    },
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|badges| {
                                if props.dealer && !props.dealer_label.is_empty() {
                                    badge(badges, theme, &props.dealer_label, BadgeTone::Dealer);
                                }
                                if props.riichi && !props.riichi_label.is_empty() {
                                    badge(badges, theme, &props.riichi_label, BadgeTone::Riichi);
                                }
                                if props.furiten && !props.furiten_label.is_empty() {
                                    badge(badges, theme, &props.furiten_label, BadgeTone::Furiten);
                                }
                            });
                        }
                    });
            };

            match props.layout {
                CharacterStageLayout::HorizontalRight => {
                    spawn_info(card);
                    spawn_portrait(card);
                }
                CharacterStageLayout::HorizontalLeft | CharacterStageLayout::Stacked => {
                    spawn_portrait(card);
                    spawn_info(card);
                }
            }
        })
        .id()
}
