//! Pure Table view model built from `rrmj_app::Match` and [`TableState`], with zero Bevy
//! UI dependencies so all formatting and legal-action presentation are unit-tested cleanly.

#[cfg(test)]
mod tests;

use rrmj_app::Match;
use rrmj_app::text::{SeatNames, hand_label, meld_label};
use rrmj_bevy_ui::atoms::button::ButtonKind;
use rrmj_bevy_ui::atoms::speech_bubble::SpeechTone;
use rrmj_core::agent::PlayerView;
use rrmj_core::rules::is_hand_dora;
use rrmj_core::tile::{Tile, Wind};
use rrmj_i18n::t;

use super::{TableAction, TableMode, TableOverlay, TableState, ordered_hand};
use crate::screens::clean_glyphs;

/// Plain tile descriptor passed to the Bevy view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileVm {
    /// Canonical lowercase SVG asset ID (`"1m"`, `"5pr"`, `"rd"`, ...).
    pub id: String,
    /// Human-readable fallback text (`"1m"`, `"5pr"`, `"rd"`).
    pub fallback: String,
    /// Whether this tile is a red five.
    pub red: bool,
    /// Whether this tile is a dora.
    pub dora: bool,
    /// Whether this tile is highlighted as the active cursor tile.
    pub selected: bool,
    /// Whether this tile is the most recent opponent discard.
    pub recent: bool,
    /// Whether to add a gap on the left (14th drawn tile).
    pub drawn_gap: bool,
    /// Optional click action when interactive.
    pub action: Option<TableAction>,
}

/// One open or closed meld displayed beside a seat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeldVm {
    /// Short localized meld kind label.
    pub kind: String,
    /// Tiles in the meld.
    pub tiles: Vec<TileVm>,
}

/// View model for one seat (in relative order: You, Right, Across, Left).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatVm {
    /// Absolute table seat index (`0..4`) for Live2D texture lookup.
    pub seat_index: usize,
    /// Localized seat name (e.g. `"East (You)"`).
    pub name: String,
    /// Wind key for portrait lookup (`"east"`, `"south"`, `"west"`, `"north"`).
    pub wind_key: &'static str,
    /// Single-letter fallback wind (`"E"`, `"S"`, `"W"`, `"N"`).
    pub wind_short: &'static str,
    /// Formatted point total (e.g. `"25,000"`).
    pub score: String,
    /// Whether this seat is the human player.
    pub is_human: bool,
    /// Whether this seat is the dealer.
    pub dealer: bool,
    /// Whether this seat declared riichi.
    pub riichi: bool,
    /// Whether this seat is in furiten.
    pub furiten: bool,
    /// Whether it is this seat's turn.
    pub active: bool,
    /// Active speech callout `(phrase, tone)`, if any.
    pub speech: Option<(String, SpeechTone)>,
    /// Seat's discard river.
    pub river: Vec<TileVm>,
    /// Seat's melds.
    pub melds: Vec<MeldVm>,
    /// Number of concealed tiles (for opponents).
    pub concealed_count: usize,
}

/// Center compass panel values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CenterVm {
    /// Round and honba heading (e.g. `"East 1 · honba 0"`).
    pub round_label: String,
    /// Wall count text.
    pub wall_label: String,
    /// Wall fullness ratio `0.0..=1.0` (out of 70 live-wall tiles).
    pub wall_fraction_pct: u8,
    /// Riichi stick pot label, if > 0.
    pub sticks_label: Option<String>,
    /// Dora indicator tiles (up to 5; unrevealed slots rendered as tile backs).
    pub dora_indicators: Vec<TileVm>,
    /// Localized "Dora" caption.
    pub dora_title: String,
}

/// One button in the floating action bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionButtonVm {
    /// Button caption.
    pub label: String,
    /// Visual style intent.
    pub kind: ButtonKind,
    /// Action dispatched on click.
    pub action: TableAction,
}

/// Complete plain view model for the Table screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableVm {
    /// Seats in relative order: `[You, Right, Across, Left]`.
    pub seats: [SeatVm; 4],
    /// Center compass well.
    pub center: CenterVm,
    /// Human's concealed hand tiles (sorted, with drawn tile gap).
    pub own_hand: Vec<TileVm>,
    /// Action bar buttons for the current decision.
    pub actions: Vec<ActionButtonVm>,
    /// Active decision timer label, if running.
    pub timer: Option<String>,
    /// Left status prompt.
    pub status: String,
    /// Right event/feedback line.
    pub message: String,
    /// Active overlay.
    pub overlay: TableOverlay,
    /// Localized badges.
    pub dealer_badge: String,
    /// Localized riichi badge.
    pub riichi_badge: String,
    /// Localized furiten badge.
    pub furiten_badge: String,
}

/// Builds a [`TableVm`] from the live `session` and `state`.
pub fn build(session: &Match, state: &TableState) -> TableVm {
    let game = session.game();
    let human = session.human_seat();
    let view = PlayerView::from_game(game, human);
    let names = SeatNames::new(view.dealer, human);
    let aka_dora = game.config().aka_dora;
    let pending_seat = game.pending_seat();
    let human_turn = session.is_human_turn();
    let menu = session.action_menu();
    let furiten = game.hand().is_furiten(human);
    let recent = recent_opponent_discard(&view);

    let (hand, has_drawn) = ordered_hand(&view);

    let seats = std::array::from_fn(|rel| {
        let seat = (human + rel) % 4;
        let seat_view = &view.seats[seat];
        let wind = seat_wind(seat, view.dealer);
        let river = seat_view
            .discards
            .iter()
            .enumerate()
            .map(|(idx, &tile)| TileVm {
                id: tile_id(tile),
                fallback: tile.to_string(),
                red: tile.is_red(),
                dora: is_dora(tile, &view.dora_indicators, aka_dora),
                selected: false,
                recent: recent == Some((seat, idx)),
                drawn_gap: false,
                action: None,
            })
            .collect();
        let melds = seat_view
            .melds
            .iter()
            .map(|meld| MeldVm {
                kind: meld_label(meld.kind()).to_owned(),
                tiles: meld
                    .tiles()
                    .iter()
                    .map(|&tile| TileVm {
                        id: tile_id(tile),
                        fallback: tile.to_string(),
                        red: tile.is_red(),
                        dora: is_dora(tile, &view.dora_indicators, aka_dora),
                        selected: false,
                        recent: false,
                        drawn_gap: false,
                        action: None,
                    })
                    .collect(),
            })
            .collect();
        SeatVm {
            seat_index: seat,
            name: names.name(seat),
            wind_key: wind_key(wind),
            wind_short: wind.as_str(),
            score: format_score(view.scores[seat]),
            is_human: rel == 0,
            dealer: seat == view.dealer,
            riichi: seat_view.riichi,
            furiten: rel == 0 && furiten,
            active: pending_seat == Some(seat),
            speech: state.callouts[seat]
                .as_ref()
                .map(|c| (clean_glyphs(&c.text), c.tone)),
            river,
            melds,
            concealed_count: seat_view.concealed_count,
        }
    });

    let own_hand = hand
        .iter()
        .enumerate()
        .map(|(idx, &tile)| {
            let playable = human_turn
                && match state.mode {
                    TableMode::Riichi => menu.riichi.contains(&tile),
                    TableMode::Normal => menu.discards.contains(&tile),
                };
            TileVm {
                id: tile_id(tile),
                fallback: tile.to_string(),
                red: tile.is_red(),
                dora: is_dora(tile, &view.dora_indicators, aka_dora),
                selected: human_turn && idx == state.cursor,
                recent: false,
                drawn_gap: has_drawn && idx + 1 == hand.len(),
                action: playable.then_some(TableAction::Tile(idx)),
            }
        })
        .collect();

    let live_remaining = game.hand().wall().live_remaining();
    let wall_fraction_pct = ((live_remaining.min(70) * 100) / 70) as u8;
    let dora_indicators = view
        .dora_indicators
        .iter()
        .map(|&tile| TileVm {
            id: tile_id(tile),
            fallback: tile.to_string(),
            red: tile.is_red(),
            dora: false,
            selected: false,
            recent: false,
            drawn_gap: false,
            action: None,
        })
        .collect();

    let round = hand_label(view.round_wind, view.kyoku);
    let center = CenterVm {
        round_label: clean_glyphs(&t!("table-round", hand = round, honba = view.honba)),
        wall_label: format!("{} {}", t!("table-wall"), live_remaining),
        wall_fraction_pct,
        sticks_label: (view.table_riichi_sticks > 0)
            .then(|| clean_glyphs(&t!("table-sticks", count = view.table_riichi_sticks))),
        dora_indicators,
        dora_title: t!("table-dora").to_owned(),
    };

    let mut actions = Vec::new();
    if human_turn && state.overlay == TableOverlay::None {
        if menu.can_tsumo {
            actions.push(ActionButtonVm {
                label: t!("action-tsumo").to_owned(),
                kind: ButtonKind::Danger,
                action: TableAction::Tsumo,
            });
        }
        if menu.can_ron {
            actions.push(ActionButtonVm {
                label: t!("action-ron").to_owned(),
                kind: ButtonKind::Danger,
                action: TableAction::Ron,
            });
        }
        if !menu.riichi.is_empty() {
            let label = match state.mode {
                TableMode::Riichi => t!("bevy-back").to_owned(),
                TableMode::Normal => t!("action-riichi").to_owned(),
            };
            actions.push(ActionButtonVm {
                label,
                kind: ButtonKind::Danger,
                action: TableAction::ToggleRiichi,
            });
        }
        if menu.can_pon {
            actions.push(ActionButtonVm {
                label: t!("action-pon").to_owned(),
                kind: ButtonKind::Call,
                action: TableAction::Pon,
            });
        }
        for (i, tiles) in menu.chi.iter().enumerate() {
            let label = if menu.chi.len() == 1 {
                t!("action-chi").to_owned()
            } else {
                format!("{} {}{}{}", t!("action-chi"), tiles[0], tiles[1], tiles[2])
            };
            actions.push(ActionButtonVm {
                label,
                kind: ButtonKind::Call,
                action: TableAction::Chi(i),
            });
        }
        if menu.can_open_kan {
            actions.push(ActionButtonVm {
                label: t!("action-open-kan").to_owned(),
                kind: ButtonKind::Call,
                action: TableAction::OpenKan,
            });
        }
        for (i, tile) in menu.closed_kans.iter().enumerate() {
            actions.push(ActionButtonVm {
                label: format!("{} {tile}", t!("action-closed-kan")),
                kind: ButtonKind::Call,
                action: TableAction::ClosedKan(i),
            });
        }
        for (i, _) in menu.kakan.iter().enumerate() {
            actions.push(ActionButtonVm {
                label: t!("action-added-kan").to_owned(),
                kind: ButtonKind::Call,
                action: TableAction::AddedKan(i),
            });
        }
        if menu.can_abort_nine_terminals {
            actions.push(ActionButtonVm {
                label: t!("action-abort").to_owned(),
                kind: ButtonKind::Neutral,
                action: TableAction::AbortNineTerminals,
            });
        }
        if !menu.discards.is_empty() {
            actions.push(ActionButtonVm {
                label: t!("action-discard").to_owned(),
                kind: ButtonKind::Primary,
                action: TableAction::DiscardSelected,
            });
        }
        if menu.can_pass {
            actions.push(ActionButtonVm {
                label: t!("action-pass").to_owned(),
                kind: ButtonKind::Neutral,
                action: TableAction::Pass,
            });
        }
    }
    actions.push(ActionButtonVm {
        label: t!("bevy-pause-btn").to_owned(),
        kind: ButtonKind::Neutral,
        action: TableAction::OpenPause,
    });

    let status = if !human_turn {
        t!("bevy-waiting-turn").to_owned()
    } else if state.mode == TableMode::Riichi {
        t!("bevy-pick-riichi").to_owned()
    } else {
        t!("bevy-table-hints").to_owned()
    };

    TableVm {
        seats,
        center,
        own_hand,
        actions,
        timer: state.timer_label.clone(),
        status: clean_glyphs(&status),
        message: clean_glyphs(&state.message),
        overlay: state.overlay.clone(),
        dealer_badge: t!("bevy-dealer-badge").to_owned(),
        riichi_badge: t!("table-riichi").to_owned(),
        furiten_badge: t!("table-furiten").to_owned(),
    }
}

/// Canonical lowercase SVG asset ID for a tile (`1m`, `5pr`, `e`, `wd`, ...).
pub fn tile_id(tile: Tile) -> String {
    tile.to_string().to_ascii_lowercase()
}

fn is_dora(tile: Tile, indicators: &[Tile], aka_dora: bool) -> bool {
    is_hand_dora(tile, indicators, aka_dora)
}

fn recent_opponent_discard(view: &PlayerView) -> Option<(usize, usize)> {
    let call = view.turn.latest_discard?;
    if call.discarder == view.seat {
        return None;
    }
    let river = &view.seats[call.discarder].discards;
    let idx = river.iter().rposition(|t| *t == call.tile)?;
    Some((call.discarder, idx))
}

fn seat_wind(seat: usize, dealer: usize) -> Wind {
    match (seat + 4 - dealer) % 4 {
        0 => Wind::East,
        1 => Wind::South,
        2 => Wind::West,
        _ => Wind::North,
    }
}

fn wind_key(wind: Wind) -> &'static str {
    match wind {
        Wind::East => "east",
        Wind::South => "south",
        Wind::West => "west",
        Wind::North => "north",
    }
}

/// Formats an integer score with thousands separators (`25000` -> `"25,000"`).
pub fn format_score(score: i32) -> String {
    let neg = score < 0;
    let digits = score.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + 3);
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if neg {
        out.push('-');
    }
    out.chars().rev().collect()
}
