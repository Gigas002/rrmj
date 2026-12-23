#[cfg(test)]
mod tests;

use crate::hand::{Concealed, Hand};
use crate::tile::{Suit, Tile, TileKind};

/// How many of each kind, by [`TileKind::index`].
type Counts = [u8; TileKind::COUNT];

fn counts_of(tiles: &[Tile]) -> Counts {
    let mut counts = [0; TileKind::COUNT];
    for tile in tiles {
        counts[tile.kind().index()] += 1;
    }
    counts
}

pub fn is_winning_hand(hand: &Hand, win_tile: Option<Tile>) -> bool {
    let held = hand.concealed().tiles();
    let mut counts = counts_of(held);
    if let Some(tile) = win_tile {
        // Ron waits have concealed.len() % 3 == 1 and need the called tile added.
        // Tsumo completes with concealed.len() % 3 == 2 and the draw already in hand
        // (matched exactly, so a red five is not "held" through a plain five).
        let ron_shape = held.len() % 3 == 1;
        if ron_shape || !held.contains(&tile) {
            counts[tile.kind().index()] += 1;
        }
    }
    is_complete(&mut counts, hand.melds().len())
}

/// Whether the concealed tiles `counts` and `open_sets` melds are a complete hand: four
/// sets and a pair, seven different pairs, or kokushi. The counts are left as they were.
fn is_complete(counts: &mut Counts, open_sets: usize) -> bool {
    let tiles: usize = counts.iter().map(|&c| usize::from(c)).sum();
    if open_sets > 4 || tiles != 3 * (4 - open_sets) + 2 {
        return false;
    }
    if open_sets == 0 && (is_seven_pairs(counts) || is_kokushi(counts)) {
        return true;
    }
    (0..TileKind::COUNT).any(|pair| {
        if counts[pair] < 2 {
            return false;
        }
        counts[pair] -= 2;
        let sets = splits_into_sets(counts);
        counts[pair] += 2;
        sets
    })
}

fn is_seven_pairs(counts: &Counts) -> bool {
    counts.iter().all(|&c| c == 0 || c == 2)
}

fn is_kokushi(counts: &Counts) -> bool {
    TileKind::all().zip(counts).all(|(kind, &count)| {
        let wanted = is_terminal_or_honor(Tile::new(kind, false));
        (count > 0) == wanted
    })
}

/// Whether the tiles are triplets and sequences with nothing left over. From the lowest
/// tile up, what triplets don't take must start sequences (three equal sequences are three
/// triplets too, so taking triplets first loses nothing).
fn splits_into_sets(counts: &Counts) -> bool {
    let (suited, honors) = counts.split_at(27);
    honors.iter().all(|&c| c % 3 == 0)
        && suited.chunks(9).all(|suit| {
            let (mut one_back, mut two_back) = (0, 0);
            for &count in suit {
                let Some(left) = count.checked_sub(one_back + two_back) else {
                    return false;
                };
                (one_back, two_back) = (left % 3, one_back);
            }
            one_back == 0 && two_back == 0
        })
}

/// Whether `hand` is one tile from complete (or, with a drawn tile, complete).
pub fn is_tenpai(hand: &Hand) -> bool {
    is_tenpai_shape(counts_of(hand.concealed().tiles()), hand.melds().len())
}

fn is_tenpai_shape(mut counts: Counts, open_sets: usize) -> bool {
    let tiles: usize = counts.iter().map(|&c| usize::from(c)).sum();
    if tiles % 3 == 2 {
        return is_complete(&mut counts, open_sets);
    }
    (0..TileKind::COUNT).any(|kind| {
        counts[kind] += 1;
        let complete = is_complete(&mut counts, open_sets);
        counts[kind] -= 1;
        complete
    })
}

/// Tile kinds that complete a 13-tile hand (red fives count as fives).
pub fn wait_kinds(hand: &Hand) -> Vec<TileKind> {
    TileKind::all()
        .filter(|&kind| is_winning_hand(hand, Some(Tile::new(kind, false))))
        .collect()
}

/// During riichi, a closed kan is allowed only of the drawn tile and only
/// when the waits stay exactly the same.
pub fn riichi_kan_keeps_wait(hand: &Hand, drawn: Tile, kan_tile: Tile) -> bool {
    if drawn.kind() != kan_tile.kind() {
        return false;
    }
    let mut before = hand.concealed().tiles().to_vec();
    let Some(pos) = before.iter().position(|&t| t == drawn) else {
        return false;
    };
    before.remove(pos);
    let Ok(before) = Hand::new(Concealed::from_tiles(before), hand.melds().to_vec()) else {
        return false;
    };

    let (kan, rest): (Vec<Tile>, Vec<Tile>) = hand
        .concealed()
        .tiles()
        .iter()
        .partition(|t| t.kind() == kan_tile.kind());
    let Ok(kan) = <[Tile; 4]>::try_from(kan) else {
        return false;
    };
    let Ok(meld) = crate::hand::Meld::closed_kan(kan) else {
        return false;
    };
    let mut melds = hand.melds().to_vec();
    melds.push(meld);
    let Ok(after) = Hand::new(Concealed::from_tiles(rest), melds) else {
        return false;
    };

    let waits = wait_kinds(&before);
    !waits.is_empty() && waits == wait_kinds(&after)
}

/// Whether the hand stays tenpai after removing one tile from the concealed hand.
pub fn is_tenpai_after_discard(hand: &Hand, discard: Tile) -> bool {
    let tiles = hand.concealed().tiles();
    if !tiles.contains(&discard) {
        return false;
    }
    let mut counts = counts_of(tiles);
    counts[discard.kind().index()] -= 1;
    is_tenpai_shape(counts, hand.melds().len())
}

pub fn is_chiitoitsu_hand(hand: &Hand, win_tile: Tile, win_type: crate::scoring::WinType) -> bool {
    if !hand.melds().is_empty() {
        return false;
    }
    let tiles = tiles_with_win_tile(hand, win_tile, win_type);
    tiles.len() == 14 && is_seven_pairs(&counts_of(&tiles))
}

pub(crate) fn all_wait_tiles() -> Vec<Tile> {
    let mut tiles = Vec::new();
    for suit in Suit::ALL {
        for rank in 1..=9 {
            tiles.push(Tile::numbered(suit, rank));
            if rank == 5 {
                tiles.push(Tile::red_five(suit));
            }
        }
    }
    for wind in crate::tile::Wind::ALL {
        tiles.push(Tile::wind(wind));
    }
    for dragon in crate::tile::Dragon::ALL {
        tiles.push(Tile::dragon(dragon));
    }
    tiles
}

pub fn is_terminal_or_honor(tile: Tile) -> bool {
    match tile.kind() {
        TileKind::Man(r) | TileKind::Pin(r) | TileKind::Sou(r) => r == 1 || r == 9,
        TileKind::Wind(_) | TileKind::Dragon(_) => true,
    }
}

/// Every tile of the winning hand (melds included), red fives as plain fives.
pub fn all_tiles_in_hand(
    hand: &Hand,
    win_tile: Tile,
    win_type: crate::scoring::WinType,
) -> Vec<Tile> {
    let mut tiles: Vec<Tile> = all_tiles_with_reds(hand, win_tile, win_type)
        .into_iter()
        .map(Tile::plain)
        .collect();
    tiles.sort();
    tiles
}

/// Every tile of the winning hand as held, keeping the aka marker.
pub(crate) fn all_tiles_with_reds(
    hand: &Hand,
    win_tile: Tile,
    win_type: crate::scoring::WinType,
) -> Vec<Tile> {
    let mut tiles = raw_tiles_with_win_tile(hand, win_tile, win_type);
    for meld in hand.melds() {
        tiles.extend_from_slice(meld.tiles());
    }
    tiles
}

/// Concealed tiles plus the winning tile (ron always adds the called tile),
/// red fives as plain fives.
pub(crate) fn tiles_with_win_tile(
    hand: &Hand,
    win_tile: Tile,
    win_type: crate::scoring::WinType,
) -> Vec<Tile> {
    raw_tiles_with_win_tile(hand, win_tile, win_type)
        .into_iter()
        .map(Tile::plain)
        .collect()
}

fn raw_tiles_with_win_tile(
    hand: &Hand,
    win_tile: Tile,
    win_type: crate::scoring::WinType,
) -> Vec<Tile> {
    // A waiting hand (3n+1 tiles) needs the winning tile added; a tsumo hand
    // already holds the drawn tile. Same rule as `is_winning_hand`.
    let _ = win_type;
    let mut tiles = hand.concealed().tiles().to_vec();
    if tiles.len() % 3 == 1 {
        tiles.push(win_tile);
    }
    tiles
}
