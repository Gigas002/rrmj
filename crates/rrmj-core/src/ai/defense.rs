use crate::agent::PlayerView;
use crate::tile::Tile;

use super::efficiency::visible_identity_count;

/// Maximum safety score returned by [`tile_safety`].
pub const SAFETY_MAX: u16 = 100;

/// Bonus applied when a numbered tile is suji-safe against a riichi opponent's discard.
pub const SUJI_BONUS: u16 = 25;

/// Bonus when three copies of a tile are visible: few are left to wait on.
pub const THREE_VISIBLE_BONUS: u16 = 40;

pub fn any_opponent_riichi(view: &PlayerView) -> bool {
    view.seats
        .iter()
        .enumerate()
        .any(|(seat, info)| seat != view.seat && info.riichi)
}

/// Higher is safer to discard under riichi pressure: the least safe the tile is against
/// any opponent in riichi.
pub fn tile_safety(view: &PlayerView, tile: Tile) -> u16 {
    let identity = tile.identity();
    let visible = visible_identity_count(view, identity);
    if visible >= 4 {
        return SAFETY_MAX;
    }
    view.seats
        .iter()
        .enumerate()
        .filter(|(seat, info)| *seat != view.seat && info.riichi)
        .map(|(_, info)| safety_against(&info.discards, tile, visible))
        .min()
        .unwrap_or_else(|| safety_against(&[], tile, visible))
}

/// How safe `tile` is against one player whose river is `discards`, with `visible` copies
/// of it in sight. A tile in that river (genbutsu) can't deal in to them: furiten.
fn safety_against(discards: &[Tile], tile: Tile, visible: u8) -> u16 {
    let identity = tile.identity();
    if discards.iter().any(|d| d.identity() == identity) {
        return SAFETY_MAX;
    }
    let mut score = u16::from(visible) * 10;
    if visible >= 3 {
        score = score.saturating_add(THREE_VISIBLE_BONUS);
    }
    match (tile.suit(), tile.rank()) {
        (Some(suit), Some(rank)) => {
            for discard in discards {
                if discard.suit() == Some(suit)
                    && let Some(d_rank) = discard.rank()
                    && rank.abs_diff(d_rank) == 3
                {
                    score = score.saturating_add(SUJI_BONUS);
                }
            }
        }
        _ if visible >= 2 => {
            // Honor tiles get safer as more copies appear in rivers and melds.
            score = score.saturating_add(15);
        }
        _ => {}
    }
    score.min(SAFETY_MAX - 1)
}
