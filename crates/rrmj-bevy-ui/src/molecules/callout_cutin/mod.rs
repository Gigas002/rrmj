//! Full-screen arcade/anime callout cut-in overlay (`CHI!`, `PON!`, `KAN!`, `RIICHI!`,
//! `RON!`, `TSUMO!`) with unique per-call animation choreography, zoomed Live2D character
//! close-up, and pure-vector SVG calligraphy wordmark.

#[cfg(test)]
mod tests;

use std::f32::consts::PI;

use bevy::prelude::*;

use crate::atoms::text::label;
use crate::tokens::metrics::{PANEL_RADIUS, SPACE};
use crate::tokens::palette::{
    AMBER, CALL_BG, DANGER_BG, DEALER_BG, FELT_DEEP, GOLD, IVORY, JADE, VERMILION, WALNUT,
    WALNUT_RAISED,
};
use crate::tokens::typography::{Role, Theme};

/// Mahjong callout category driving unique full-screen cut-in colors and choreography.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CutinKind {
    /// Open sequence (`CHI!`): emerald speed-slash horizontal sweep.
    Chi,
    /// Open triplet (`PON!`): jade-gold punch-zoom bounce.
    Pon,
    /// Quad (`KAN!`): heavy molten-amber drop-slam with shake.
    Kan,
    /// Riichi declaration (`RIICHI!`): crimson-vermilion dim + electric gold rail lock.
    Riichi,
    /// Win by discard (`RON!`): intense obsidian-crimson flash + impact earthquake shake.
    Ron,
    /// Self-drawn win (`TSUMO!`): radiant golden bloom + rising celestial float.
    Tsumo,
}

impl CutinKind {
    /// Lowercase asset key matching `assets/media/callouts/<key>.svg`.
    pub const fn asset_key(self) -> &'static str {
        match self {
            Self::Chi => "chi",
            Self::Pon => "pon",
            Self::Kan => "kan",
            Self::Riichi => "riichi",
            Self::Ron => "ron",
            Self::Tsumo => "tsumo",
        }
    }

    /// Total display duration in seconds for this cut-in animation.
    pub const fn duration(self) -> f32 {
        match self {
            Self::Chi => 1.20,
            Self::Pon => 1.25,
            Self::Kan => 1.45,
            Self::Riichi => 1.65,
            Self::Ron | Self::Tsumo => 2.00,
        }
    }

    /// Palette tuple `(backdrop, band_bg, border_primary, border_secondary, flash)`.
    pub const fn palette(self) -> (Color, Color, Color, Color, Color) {
        match self {
            Self::Chi => (FELT_DEEP, CALL_BG, JADE, GOLD, JADE),
            Self::Pon => (FELT_DEEP, CALL_BG, GOLD, JADE, GOLD),
            Self::Kan => (WALNUT, DEALER_BG, GOLD, AMBER, GOLD),
            Self::Riichi => (WALNUT, DANGER_BG, VERMILION, GOLD, VERMILION),
            Self::Ron => (Color::srgb_u8(16, 4, 4), DANGER_BG, VERMILION, GOLD, IVORY),
            Self::Tsumo => (Color::srgb_u8(28, 20, 6), DEALER_BG, GOLD, IVORY, GOLD),
        }
    }

    /// Evaluates the deterministic animation pose at normalized `progress` (`0.0..=1.0`).
    pub fn frame_state(self, progress: f32, reduced_motion: bool) -> CutinFrame {
        let t = progress.clamp(0.0, 1.0);
        let fade_in = (t / 0.12).min(1.0);
        let fade_out = ((1.0 - t) / 0.22).min(1.0);
        let alpha = (fade_in * fade_out).clamp(0.0, 1.0);

        if reduced_motion {
            return CutinFrame {
                backdrop_alpha: alpha * 0.58,
                flash_alpha: 0.0,
                banner_alpha: alpha,
                offset_x: 0.0,
                offset_y: 0.0,
                scale: 1.0,
                stripe_width_pct: 100.0,
            };
        }

        match self {
            Self::Chi => {
                // Fast left-to-right wind slash sweep + clean exit right.
                let enter = ease_out_cubic((t / 0.20).min(1.0));
                let exit = ease_in_cubic(((t - 0.78) / 0.22).clamp(0.0, 1.0));
                let offset_x = -460.0 * (1.0 - enter) + 340.0 * exit;
                let flash = (1.0 - (t / 0.14).min(1.0)) * 0.24;
                CutinFrame {
                    backdrop_alpha: alpha * 0.45,
                    flash_alpha: flash,
                    banner_alpha: alpha,
                    offset_x,
                    offset_y: -8.0 * (1.0 - enter),
                    scale: 0.96 + 0.06 * enter,
                    stripe_width_pct: 100.0 * enter,
                }
            }
            Self::Pon => {
                // Snappy punch-zoom bounce with overshoot shockwave.
                let enter = (t / 0.18).min(1.0);
                let bounce = 1.0 + 0.34 * (1.0 - enter) * (enter * PI * 2.0).cos().abs();
                let flash = (1.0 - (t / 0.15).min(1.0)) * 0.30;
                CutinFrame {
                    backdrop_alpha: alpha * 0.50,
                    flash_alpha: flash,
                    banner_alpha: alpha,
                    offset_x: 0.0,
                    offset_y: -18.0 * (1.0 - ease_out_cubic(enter)),
                    scale: bounce,
                    stripe_width_pct: 100.0,
                }
            }
            Self::Kan => {
                // Heavy drop-slam from above + decaying low-frequency impact shake.
                let drop = ease_out_cubic((t / 0.16).min(1.0));
                let shake_env = ((1.0 - t * 2.2).max(0.0)).powi(2);
                let shake_x = (t * 54.0).sin() * 14.0 * shake_env;
                let shake_y = (t * 42.0).cos() * 10.0 * shake_env;
                let flash = (1.0 - (t / 0.18).min(1.0)) * 0.36;
                CutinFrame {
                    backdrop_alpha: alpha * 0.56,
                    flash_alpha: flash,
                    banner_alpha: alpha,
                    offset_x: shake_x,
                    offset_y: -140.0 * (1.0 - drop) + shake_y,
                    scale: 1.18 - 0.16 * drop,
                    stripe_width_pct: 100.0,
                }
            }
            Self::Riichi => {
                // Dramatic crimson dim, razor gold rail expansion, slow glide lock.
                let enter = ease_out_cubic((t / 0.24).min(1.0));
                let electric = ((1.0 - t * 2.8).max(0.0)) * (t * 85.0).sin() * 6.0;
                let flash = (1.0 - (t / 0.16).min(1.0)) * 0.42;
                CutinFrame {
                    backdrop_alpha: alpha * 0.68,
                    flash_alpha: flash,
                    banner_alpha: alpha,
                    offset_x: 260.0 * (1.0 - enter) + electric,
                    offset_y: 0.0,
                    scale: 1.08 - 0.06 * enter,
                    stripe_width_pct: 100.0 * (t / 0.18).min(1.0),
                }
            }
            Self::Ron => {
                // Maximum-impact explosive crimson flash + fierce multi-axis earthquake shake!
                let slam = ease_out_cubic((t / 0.12).min(1.0));
                let shake_env = ((1.0 - t * 1.9).max(0.0)).powi(2);
                let shake_x = (t * 78.0).sin() * 22.0 * shake_env;
                let shake_y = (t * 63.0).cos() * 16.0 * shake_env;
                let flash = (1.0 - (t / 0.14).min(1.0)) * 0.62;
                CutinFrame {
                    backdrop_alpha: alpha * 0.78,
                    flash_alpha: flash,
                    banner_alpha: alpha,
                    offset_x: shake_x,
                    offset_y: shake_y,
                    scale: 1.42 - 0.36 * slam,
                    stripe_width_pct: 100.0,
                }
            }
            Self::Tsumo => {
                // Radiant golden sunrise bloom + graceful buoyant rise!
                let rise = ease_out_cubic((t / 0.24).min(1.0));
                let glow_pulse = 1.0 + 0.04 * (t * PI * 3.0).sin();
                let flash = (1.0 - (t / 0.22).min(1.0)) * 0.52;
                CutinFrame {
                    backdrop_alpha: alpha * 0.72,
                    flash_alpha: flash,
                    banner_alpha: alpha,
                    offset_x: 0.0,
                    offset_y: 120.0 * (1.0 - rise),
                    scale: (0.86 + 0.18 * rise) * glow_pulse,
                    stripe_width_pct: 100.0 * rise,
                }
            }
        }
    }
}

/// Evaluated visual state for one frame of a [`CutinKind`] animation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CutinFrame {
    /// Full-screen dim backdrop alpha (`0.0..=1.0`).
    pub backdrop_alpha: f32,
    /// Brief full-screen impact flash alpha (`0.0..=1.0`).
    pub flash_alpha: f32,
    /// Main cut-in band opacity (`0.0..=1.0`).
    pub banner_alpha: f32,
    /// Horizontal offset of the cut-in content in logical pixels.
    pub offset_x: f32,
    /// Vertical offset of the cut-in content in logical pixels.
    pub offset_y: f32,
    /// Dynamic wordmark/band scale factor.
    pub scale: f32,
    /// Horizontal expansion percentage (`0.0..=100.0`) of the top/bottom accent rails.
    pub stripe_width_pct: f32,
}

/// Plain values describing one frame of a full-screen callout cut-in (no domain types).
#[derive(Clone)]
pub struct CalloutCutinProps {
    /// Which mahjong callout animation to play.
    pub kind: CutinKind,
    /// Calling player's formatted seat name (e.g. `"South (Right)"`).
    pub seat_name: String,
    /// Displayed phrase (fallback if `wordmark` is missing, or subtitle if custom).
    pub phrase: String,
    /// Optional pure-vector calligraphy banner image handle from `TableMedia::callout`.
    pub wordmark: Option<Handle<Image>>,
    /// Optional zoomed-in live character portrait / Live2D texture handle.
    pub character: Option<Handle<Image>>,
    /// Normalized animation progress (`0.0..=1.0`).
    pub progress: f32,
    /// Respects the user's reduced-motion setting.
    pub reduced_motion: bool,
}

/// Spawns a full-screen non-blocking arcade cut-in overlay (`GlobalZIndex(20)`) and returns
/// its root entity.
pub fn callout_cutin(commands: &mut Commands, theme: &Theme, props: &CalloutCutinProps) -> Entity {
    let frame = props.kind.frame_state(props.progress, props.reduced_motion);
    let (backdrop, band_bg, border_primary, border_secondary, flash) = props.kind.palette();
    let wordmark_w = (680.0 * frame.scale).clamp(480.0, 880.0);
    let wordmark_h = (166.0 * frame.scale).clamp(118.0, 214.0);
    let band_h = (232.0 * (0.85 + 0.15 * frame.scale)).clamp(200.0, 286.0);

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                width: percent(100.0),
                height: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(backdrop.with_alpha(frame.backdrop_alpha)),
            GlobalZIndex(20),
            Pickable::IGNORE,
        ))
        .with_children(|overlay| {
            // Brief full-screen impact flash layer
            if frame.flash_alpha > 0.01 {
                overlay.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(flash.with_alpha(frame.flash_alpha)),
                    Pickable::IGNORE,
                ));
            }

            // Sweeping full-width cut-in lacquer band
            overlay
                .spawn((
                    Node {
                        width: percent(100.0),
                        height: px(band_h),
                        margin: UiRect {
                            left: px(frame.offset_x),
                            top: px(frame.offset_y),
                            ..default()
                        },
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(band_bg.with_alpha(0.92 * frame.banner_alpha)),
                    Pickable::IGNORE,
                ))
                .with_children(|band| {
                    // Top metallic double rail
                    band.spawn((
                        Node {
                            width: percent(frame.stripe_width_pct),
                            height: px(5.0),
                            ..default()
                        },
                        BackgroundColor(border_primary.with_alpha(frame.banner_alpha)),
                        Pickable::IGNORE,
                    ));

                    // Center stage: zoomed live character close-up + calligraphy wordmark
                    band.spawn((
                        Node {
                            width: percent(100.0),
                            flex_grow: 1.0,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: px(SPACE[4]),
                            padding: UiRect::horizontal(px(SPACE[5])),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|row| {
                        if let Some(portrait) = &props.character {
                            row.spawn((
                                Node {
                                    width: px(188.0),
                                    height: px(216.0),
                                    flex_shrink: 0.0,
                                    border: UiRect::all(px(3.0)),
                                    border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(WALNUT_RAISED.with_alpha(frame.banner_alpha)),
                                BorderColor::all(border_secondary.with_alpha(frame.banner_alpha)),
                                Pickable::IGNORE,
                            ))
                            .with_children(|frame_node| {
                                frame_node.spawn((
                                    Node {
                                        width: percent(100.0),
                                        height: percent(100.0),
                                        ..default()
                                    },
                                    ImageNode::new(portrait.clone())
                                        .with_color(Color::WHITE.with_alpha(frame.banner_alpha)),
                                    Pickable::IGNORE,
                                ));
                            });
                        }

                        row.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: px(SPACE[1]),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|center| {
                            if let Some(wordmark) = &props.wordmark {
                                center.spawn((
                                    Node {
                                        width: px(wordmark_w),
                                        height: px(wordmark_h),
                                        ..default()
                                    },
                                    ImageNode::new(wordmark.clone())
                                        .with_color(Color::WHITE.with_alpha(frame.banner_alpha)),
                                    Pickable::IGNORE,
                                ));
                            } else {
                                center.spawn(label(
                                    theme,
                                    Role::Title,
                                    &props.phrase,
                                    IVORY.with_alpha(frame.banner_alpha),
                                ));
                            }

                            // Calling seat attribution (+ custom phrase subtitle when distinct)
                            let caption = if !props.seat_name.is_empty()
                                && !props.phrase.is_empty()
                                && !props
                                    .phrase
                                    .eq_ignore_ascii_case(&format!("{}!", props.kind.asset_key()))
                            {
                                format!("{}  |  {}", props.seat_name, props.phrase)
                            } else if !props.seat_name.is_empty() {
                                props.seat_name.clone()
                            } else {
                                props.phrase.clone()
                            };
                            if !caption.is_empty() {
                                center
                                    .spawn((
                                        Node {
                                            padding: UiRect::axes(px(SPACE[3]), px(SPACE[0])),
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(PANEL_RADIUS)),
                                            ..default()
                                        },
                                        BackgroundColor(
                                            WALNUT.with_alpha(0.9 * frame.banner_alpha),
                                        ),
                                        BorderColor::all(
                                            border_secondary.with_alpha(frame.banner_alpha),
                                        ),
                                        Pickable::IGNORE,
                                    ))
                                    .with_children(|pill| {
                                        pill.spawn(label(
                                            theme,
                                            Role::Action,
                                            &caption,
                                            IVORY.with_alpha(frame.banner_alpha),
                                        ));
                                    });
                            }
                        });
                    });

                    // Bottom metallic rail
                    band.spawn((
                        Node {
                            width: percent(frame.stripe_width_pct),
                            height: px(5.0),
                            ..default()
                        },
                        BackgroundColor(border_secondary.with_alpha(frame.banner_alpha)),
                        Pickable::IGNORE,
                    ));
                });
        })
        .id()
}

fn ease_out_cubic(x: f32) -> f32 {
    let inv = 1.0 - x.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

fn ease_in_cubic(x: f32) -> f32 {
    let c = x.clamp(0.0, 1.0);
    c * c * c
}
