//! Whether a hand can still win with a yaku: an open hand without one can reach tenpai but
//! never win (the engine refuses a win without a yaku), so a call that leaves none is a
//! wasted hand.

#[cfg(test)]
mod tests;

use crate::agent::PlayerView;
use crate::game::RoundWind;
use crate::hand::{Hand, MeldKind};
use crate::tile::{Suit, Tile, TileKind, Wind};

/// Whether `hand` has a plausible yaku for `view`'s seat: a closed hand always does (riichi,
/// menzen tsumo); an open one needs a value triplet (a dragon, the seat or round wind), a
/// shape all of simples (tanyao) with at most one tile left to discard, or one suit plus
/// honors (honitsu, chinitsu) with at most two tiles of other suits.
pub fn has_yaku_path(hand: &Hand, view: &PlayerView) -> bool {
    if hand.is_closed() {
        return true;
    }
    has_value_triplet(hand, view) || tanyao_reachable(hand) || flush_reachable(hand)
}

fn value_tiles(view: &PlayerView) -> [Tile; 2] {
    let round = match view.round_wind {
        RoundWind::East => Wind::East,
        RoundWind::South => Wind::South,
    };
    let seat = Wind::ALL[(view.seat + 4 - view.dealer) % 4];
    [Tile::wind(round), Tile::wind(seat)]
}

fn is_value(tile: Tile, view: &PlayerView) -> bool {
    matches!(tile.kind(), TileKind::Dragon(_))
        || value_tiles(view)
            .iter()
            .any(|value| value.matches_identity(tile))
}

fn has_value_triplet(hand: &Hand, view: &PlayerView) -> bool {
    let in_melds = hand
        .melds()
        .iter()
        .any(|meld| !matches!(meld.kind(), MeldKind::Chi) && is_value(meld.tiles()[0], view));
    let concealed = hand.concealed().tiles();
    let in_hand = concealed.iter().any(|&tile| {
        is_value(tile, view)
            && concealed
                .iter()
                .filter(|t| t.matches_identity(tile))
                .count()
                >= 3
    });
    in_melds || in_hand
}

fn is_simple(tile: Tile) -> bool {
    tile.rank().is_some_and(|rank| (2..=8).contains(&rank))
}

fn tanyao_reachable(hand: &Hand) -> bool {
    let melds_simple = hand
        .melds()
        .iter()
        .all(|meld| meld.tiles().iter().all(|&tile| is_simple(tile)));
    let outside = hand
        .concealed()
        .tiles()
        .iter()
        .filter(|&&tile| !is_simple(tile))
        .count();
    melds_simple && outside <= 1
}

fn flush_reachable(hand: &Hand) -> bool {
    let mut suit: Option<Suit> = None;
    for tile in hand.melds().iter().flat_map(|meld| meld.tiles()) {
        match (tile.suit(), suit) {
            (None, _) => {}
            (Some(s), None) => suit = Some(s),
            (Some(s), Some(seen)) if s == seen => {}
            (Some(_), Some(_)) => return false,
        }
    }
    let off_suit = |s: Suit| {
        hand.concealed()
            .tiles()
            .iter()
            .filter(|tile| tile.suit().is_some_and(|t| t != s))
            .count()
    };
    match suit {
        Some(s) => off_suit(s) <= 2,
        // Honor melds only: any suit may be the flush's.
        None => Suit::ALL.iter().any(|&s| off_suit(s) <= 2),
    }
}
