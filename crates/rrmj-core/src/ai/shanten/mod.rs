//! How far a hand is from tenpai and which tiles bring it closer, from its tile counts.
//!
//! A hand's sets, partial sets and head never cross suits, so each suit (and the honors) is
//! split on its own into the most partial sets for each number of sets, and the four results
//! are added up. Trying a draw or a discard then redoes one suit, not the whole hand.

#[cfg(test)]
mod tests;

use std::ops::Range;

use crate::agent::PlayerView;
use crate::hand::Hand;
use crate::tile::{Dragon, Tile, TileKind, Wind};

use super::efficiency::{KINDS, remaining_by_kind};

/// The kinds of each group: the three suits, then the honors.
const GROUPS: [Range<usize>; 4] = [0..9, 9..18, 18..27, 27..34];

/// The kinds kokushi needs.
const TERMINALS_AND_HONORS: [usize; 13] = [0, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33];

/// Tile kinds 0..34: man 1–9, pin 1–9, sou 1–9, winds E S W N, dragons W G R.
pub(crate) fn kind_index(tile: Tile) -> usize {
    match tile.kind() {
        TileKind::Man(rank) => usize::from(rank - 1),
        TileKind::Pin(rank) => 9 + usize::from(rank - 1),
        TileKind::Sou(rank) => 18 + usize::from(rank - 1),
        TileKind::Wind(wind) => 27 + Wind::ALL.iter().position(|w| *w == wind).unwrap_or(0),
        TileKind::Dragon(dragon) => 31 + Dragon::ALL.iter().position(|d| *d == dragon).unwrap_or(0),
    }
}

/// Shanten: `-1` = complete hand, `0` = tenpai, `n` = n tiles from tenpai.
///
/// Works on 13- and 14-tile shapes (counting open melds as sets): a 14-tile
/// hand reports the shanten left after its best discard.
pub fn shanten_to_tenpai(hand: &Hand) -> i8 {
    Shape::new(hand).shanten()
}

/// Aggregate hand quality for AI comparisons (lower shanten is better).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandStrength {
    pub shanten: i8,
    /// Tile kinds that lower the shanten (after the best discard for 14 tiles).
    pub ukeire: usize,
    /// How many copies of them are unseen.
    pub weighted: u32,
}

impl HandStrength {
    pub fn improves_over(self, baseline: Self, accept_equal_ukeire: bool) -> bool {
        if self.shanten != baseline.shanten {
            return self.shanten < baseline.shanten;
        }
        if self.ukeire != baseline.ukeire {
            return self.ukeire > baseline.ukeire
                || (accept_equal_ukeire && self.ukeire == baseline.ukeire);
        }
        self.weighted > baseline.weighted
    }

    pub fn is_better_than(self, other: Self) -> bool {
        self.shanten < other.shanten
            || (self.shanten == other.shanten && self.ukeire > other.ukeire)
            || (self.shanten == other.shanten
                && self.ukeire == other.ukeire
                && self.weighted > other.weighted)
    }

    /// The kinds that complete the hand: its ukeire once tenpai, else none.
    pub fn waits(self) -> usize {
        if self.shanten == 0 { self.ukeire } else { 0 }
    }
}

/// The strength of `hand`, its improving tiles counted against what `view` shows.
pub fn evaluate_hand(hand: &Hand, view: &PlayerView) -> HandStrength {
    let mut shape = Shape::new(hand);
    let shanten = shape.shanten();
    let remaining = remaining_by_kind(view);
    let (mut ukeire, mut weighted) = (0, 0);
    match hand.concealed().len() % 3 {
        1 => (ukeire, weighted) = shape.improving(&remaining),
        2 if shanten < 0 => (ukeire, weighted) = (KINDS, 4),
        2 => {
            // Ukeire only counts among discards that keep the best shanten.
            for kind in 0..KINDS {
                if shape.counts[kind] == 0 {
                    continue;
                }
                shape.counts[kind] -= 1;
                let mut after = shape.with_group_of(kind);
                shape.counts[kind] += 1;
                if after.shanten() == shanten {
                    let (kinds, copies) = after.improving(&remaining);
                    ukeire = ukeire.max(kinds);
                    weighted = weighted.max(copies);
                }
            }
        }
        _ => {}
    }
    HandStrength {
        shanten,
        ukeire,
        weighted,
    }
}

/// A hand as tile counts, with the splits of each group.
#[derive(Clone)]
struct Shape {
    counts: [u8; KINDS],
    melds: usize,
    groups: [Splits; 4],
}

impl Shape {
    fn new(hand: &Hand) -> Self {
        let mut counts = [0; KINDS];
        for &tile in hand.concealed().tiles() {
            counts[kind_index(tile)] += 1;
        }
        Self {
            counts,
            melds: hand.melds().len(),
            groups: GROUPS.map(|range| Splits::of(&counts[range])),
        }
    }

    fn group_of(kind: usize) -> usize {
        (kind / 9).min(3)
    }

    /// This shape after a change to `kind`'s count: only its group is split again.
    fn with_group_of(&self, kind: usize) -> Self {
        let group = Self::group_of(kind);
        let mut shape = self.clone();
        shape.groups[group] = Splits::of(&self.counts[GROUPS[group].clone()]);
        shape
    }

    fn shanten(&self) -> i8 {
        let all = self.groups.iter().fold(Splits::EMPTY, |a, b| a.plus(b));
        self.shanten_with(&all)
    }

    /// The shanten when the whole hand splits as `all`.
    fn shanten_with(&self, all: &Splits) -> i8 {
        let normal = all.shanten(self.melds);
        if self.melds > 0 {
            return normal;
        }
        normal.min(self.chiitoitsu()).min(self.kokushi())
    }

    fn chiitoitsu(&self) -> i8 {
        let pairs = self.counts.iter().filter(|&&c| c >= 2).count() as i8;
        let kinds = self.counts.iter().filter(|&&c| c >= 1).count() as i8;
        6 - pairs + (7 - kinds).max(0)
    }

    fn kokushi(&self) -> i8 {
        let held = |least: u8| {
            TERMINALS_AND_HONORS
                .iter()
                .filter(|&&kind| self.counts[kind] >= least)
                .count() as i8
        };
        13 - held(1) - held(2).min(1)
    }

    /// Of a 13-tile shape: how many kinds lower its shanten, and how many copies of them
    /// `remaining` has. The counts are left as they were.
    fn improving(&mut self, remaining: &[u8; KINDS]) -> (usize, u32) {
        let base = self.shanten();
        let (mut kinds, mut copies) = (0, 0);
        for group in 0..GROUPS.len() {
            let others = (0..GROUPS.len())
                .filter(|&other| other != group)
                .fold(Splits::EMPTY, |all, other| all.plus(&self.groups[other]));
            for kind in GROUPS[group].clone() {
                self.counts[kind] += 1;
                let drawn = Splits::of(&self.counts[GROUPS[group].clone()]);
                if self.shanten_with(&others.plus(&drawn)) < base {
                    kinds += 1;
                    copies += u32::from(remaining[kind]);
                }
                self.counts[kind] -= 1;
            }
        }
        (kinds, copies)
    }
}

/// The most partial sets a group of tiles splits into, by whether the head is taken from it
/// and by its number of sets (0 to 4); [`Splits::NONE`] where no split has them.
#[derive(Clone, Copy)]
struct Splits([[i8; 5]; 2]);

impl Splits {
    const NONE: i8 = -1;

    /// No tiles: no head, no set, no partial set.
    const EMPTY: Self = {
        let mut table = [[Self::NONE; 5]; 2];
        table[0][0] = 0;
        Self(table)
    };

    /// Every split of one group's counts: nine of a suit, or the seven honors.
    fn of(group: &[u8]) -> Self {
        let mut counts = [0; 9];
        counts[..group.len()].copy_from_slice(group);
        let suited = group.len() == 9;
        let mut splits = Self([[Self::NONE; 5]; 2]);
        splits.search(&mut counts, suited, (0, 0), 0, 0);
        for kind in 0..group.len() {
            if counts[kind] >= 2 {
                counts[kind] -= 2;
                splits.search(&mut counts, suited, (1, 0), 0, 0);
                counts[kind] += 2;
            }
        }
        splits
    }

    /// Records every split of `counts` from `rank` on, given the `(head, sets)` and the
    /// partial sets already taken.
    fn search(
        &mut self,
        counts: &mut [u8; 9],
        suited: bool,
        (head, sets): (usize, usize),
        partials: i8,
        rank: usize,
    ) {
        let Some(rank) = (rank..9).find(|&r| counts[r] > 0) else {
            let most = &mut self.0[head][sets];
            *most = partials.max(*most);
            return;
        };
        let has = |offset: usize| suited && rank + offset < 9 && counts[rank + offset] > 0;
        let (next, after) = (has(1), has(2));
        let same = counts[rank];
        let mut take = |tiles: &[usize], sets: usize, partials: i8| {
            for offset in tiles {
                counts[rank + offset] -= 1;
            }
            self.search(counts, suited, (head, sets), partials, rank);
            for offset in tiles {
                counts[rank + offset] += 1;
            }
        };
        if sets < 4 {
            if same >= 3 {
                take(&[0, 0, 0], sets + 1, partials);
            }
            if next && after {
                take(&[0, 1, 2], sets + 1, partials);
            }
        }
        if partials < 4 {
            if same >= 2 {
                take(&[0, 0], sets, partials + 1);
            }
            if next {
                take(&[0, 1], sets, partials + 1);
            }
            if after {
                take(&[0, 2], sets, partials + 1);
            }
        }
        // Leave one copy of this tile unused.
        take(&[0], sets, partials);
    }

    /// The splits of two groups together.
    fn plus(&self, other: &Self) -> Self {
        let mut sum = Self([[Self::NONE; 5]; 2]);
        for (head_a, head_b) in [(0, 0), (0, 1), (1, 0)] {
            for (sets_a, &a) in self.0[head_a].iter().enumerate() {
                for (sets_b, &b) in other.0[head_b].iter().enumerate() {
                    if a == Self::NONE || b == Self::NONE || sets_a + sets_b > 4 {
                        continue;
                    }
                    let most = &mut sum.0[head_a + head_b][sets_a + sets_b];
                    *most = (a + b).max(*most);
                }
            }
        }
        sum
    }

    /// The shanten of a whole hand that splits so, `melds` of its sets already called.
    fn shanten(&self, melds: usize) -> i8 {
        let mut best = i8::MAX;
        for (head, splits) in self.0.iter().enumerate() {
            for (sets, &partials) in splits.iter().enumerate() {
                if partials != Self::NONE {
                    let sets = (sets + melds).min(4) as i8;
                    let partials = partials.min(4 - sets);
                    best = best.min(8 - 2 * sets - partials - head as i8);
                }
            }
        }
        best
    }
}
