use crate::agent::PlayerView;
use crate::tile::{Tile, TileIdentity, TileKind};

/// Every tile `view` shows: its own hand, every river, every meld.
fn visible_tiles(view: &PlayerView) -> impl Iterator<Item = Tile> + '_ {
    let table = view.seats.iter().flat_map(|seat| {
        let melds = seat.melds.iter().flat_map(|meld| meld.tiles());
        seat.discards.iter().chain(melds)
    });
    view.own_concealed.iter().chain(table).copied()
}

/// Copies of each kind not yet visible on the table or in the concealed hand.
pub(crate) fn remaining_by_kind(view: &PlayerView) -> [u8; TileKind::COUNT] {
    let mut remaining = [4u8; TileKind::COUNT];
    for tile in visible_tiles(view) {
        let left = &mut remaining[tile.kind().index()];
        *left = left.saturating_sub(1);
    }
    remaining
}

/// How many copies of `identity` `view` shows.
pub fn visible_identity_count(view: &PlayerView, identity: TileIdentity) -> u8 {
    let count = visible_tiles(view)
        .filter(|tile| tile.identity() == identity)
        .count();
    u8::try_from(count).unwrap_or(u8::MAX)
}
