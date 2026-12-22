use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{RngExt, SeedableRng};

use super::*;
use crate::ai::efficiency::KINDS;
use crate::game::Game;
use crate::hand::{Concealed, Meld};
use crate::rules::RulesConfig;

fn hand(spec: &str, melds: Vec<Meld>) -> Hand {
    let tiles = spec
        .split_whitespace()
        .map(|t| t.parse().expect("tile"))
        .collect();
    Hand::new(Concealed::from_tiles(tiles), melds).unwrap()
}

/// A view that shows nothing but its own (irrelevant) hand.
fn view() -> PlayerView {
    let mut view = PlayerView::from_game(&Game::new(RulesConfig::standard(), 1).unwrap(), 0);
    view.own_concealed.clear();
    view
}

#[test]
fn shanten_matches_hand_counted_values() {
    let cases = [
        // complete standard hand
        ("1m 2m 3m 4p 5p 6p 7s 8s 9s E E E 2p 2p", -1),
        // tenpai: 1p/4p
        ("1m 2m 3m 4m 5m 6m 7m 8m 9m 1p 2p 3p 4p", 0),
        // tenpai: 2p5p, 9s in triplet
        ("2m 3m 4m 2p 3p 4p 5p 6s 7s 8s 9s 9s 9s", 0),
        // 13-sided kokushi
        ("1m 9m 1p 9p 1s 9s E S W N wd gd rd", 0),
        // chiitoitsu tenpai
        ("1m 1m 3p 3p 5s 5s 7s 7s E E gd gd 9m", 0),
        // 789s, green-dragon head, 56m and 34p partials: 8 - 2 - 2 - 1 = 3
        ("3m 5m 6m 9m 3p 4p 1s 4s 7s 8s 9s 9s gd gd", 3),
        // nothing connected; ten terminal/honor kinds: kokushi 13 - 10 = 3
        ("1m 5m 9m 1p 5p 9p 1s 5s 9s E S W N", 3),
    ];
    for (spec, expected) in cases {
        assert_eq!(shanten_to_tenpai(&hand(spec, vec![])), expected, "{spec}");
    }
}

#[test]
fn strength_counts_improving_kinds_and_their_copies() {
    // 1-shanten 13 tiles: 123m 456p 78s 99s 34m + E (a 2m/5m or 6s/9s, among others).
    let one_away = hand("1m 2m 3m 4p 5p 6p 7s 8s 9s 9s 3m 4m E", vec![]);
    let strength = evaluate_hand(&one_away, &view());
    assert_eq!(strength.shanten, 1);
    assert!(strength.ukeire >= 4);
    assert_eq!(strength.waits(), 0);

    // Tenpai on 1p and 4p: seven copies, since the hand holds one of each.
    let tenpai = hand("1m 2m 3m 4m 5m 6m 7m 8m 9m 1p 2p 3p 4p", vec![]);
    let mut seen = view();
    seen.own_concealed = tenpai.concealed().tiles().to_vec();
    let strength = evaluate_hand(&tenpai, &seen);
    assert_eq!((strength.ukeire, strength.weighted), (2, 6));
}

#[test]
fn an_open_hand_after_a_call_is_judged_by_its_best_discard() {
    let five = "5m".parse().unwrap();
    let meld = Meld::pon([five; 3], five).unwrap();
    let after_call = hand("2p 3p 4p 2s 3s 4s 5s 6s 7s 8s 9s", vec![meld]);
    let strength = evaluate_hand(&after_call, &view());
    assert_eq!(strength.shanten, 0);
    assert!(strength.ukeire > 0);
}

/// The plain search over the whole hand this module's split by suit replaced: slow, and
/// simple enough to check the fast one against.
mod reference {
    use super::*;

    pub fn shanten(counts: &[u8; KINDS], melds: i8) -> i8 {
        let mut work = *counts;
        let mut best = search(&mut work, 0, melds, 0);
        for kind in 0..KINDS {
            if work[kind] >= 2 {
                work[kind] -= 2;
                best = best.min(search(&mut work, 0, melds, 0) - 1);
                work[kind] += 2;
            }
        }
        if melds == 0 {
            let pairs = counts.iter().filter(|&&c| c >= 2).count() as i8;
            let kinds = counts.iter().filter(|&&c| c >= 1).count() as i8;
            best = best.min(6 - pairs + (7 - kinds).max(0));
            let held = TERMINALS_AND_HONORS.iter().filter(|&&k| counts[k] > 0);
            let pair = TERMINALS_AND_HONORS.iter().any(|&k| counts[k] >= 2);
            best = best.min(13 - held.count() as i8 - i8::from(pair));
        }
        best
    }

    fn search(counts: &mut [u8; KINDS], start: usize, sets: i8, partials: i8) -> i8 {
        let Some(kind) = (start..KINDS).find(|&k| counts[k] > 0) else {
            return 8 - 2 * sets - partials.min(4 - sets);
        };
        let run = |offset: usize| kind < 27 && kind % 9 + offset < 9;
        let mut groups: Vec<(Vec<usize>, i8, i8)> = vec![(vec![0], 0, 0), (vec![0, 0, 0], 1, 0)];
        if run(2) {
            groups.push((vec![0, 1, 2], 1, 0));
        }
        if sets + partials < 4 {
            groups.push((vec![0, 0], 0, 1));
            if run(1) {
                groups.push((vec![0, 1], 0, 1));
            }
            if run(2) {
                groups.push((vec![0, 2], 0, 1));
            }
        }
        let mut best = i8::MAX;
        for (tiles, set, partial) in groups {
            let before = *counts;
            let fits = tiles.iter().all(|&offset| {
                let held = counts[kind + offset] > 0;
                counts[kind + offset] = counts[kind + offset].saturating_sub(1);
                held
            });
            if fits {
                best = best.min(search(counts, kind, sets + set, partials + partial));
            }
            *counts = before;
        }
        best
    }

    /// The kinds that lower the shanten of a 13-tile shape.
    pub fn improving(counts: &[u8; KINDS], melds: i8) -> usize {
        let base = shanten(counts, melds);
        (0..KINDS)
            .filter(|&kind| {
                let mut drawn = *counts;
                drawn[kind] += 1;
                shanten(&drawn, melds) < base
            })
            .count()
    }
}

/// Random hands of every size, some of one or two suits (where splits are many), agree with
/// the plain search on the shanten and, for waiting shapes, on the improving kinds.
#[test]
fn random_hands_agree_with_the_plain_search() {
    let mut rng = StdRng::seed_from_u64(7);
    let pon = |rank| Meld::pon([Tile::man(rank); 3], Tile::man(rank)).unwrap();
    for round in 0..120 {
        let melds = rng.random_range(0..=3_usize);
        let kinds = [34, 34, 18, 9][round % 4];
        let mut pool: Vec<Tile> = all_kinds()
            .into_iter()
            .take(kinds)
            .flat_map(|tile| [tile; 4])
            .collect();
        pool.shuffle(&mut rng);
        let len = 13 - 3 * melds + round / 4 % 2;
        pool.truncate(len);
        let melds: Vec<Meld> = (1..=melds as u8).map(pon).collect();
        let open = melds.len() as i8;
        let hand = Hand::new(Concealed::from_tiles(pool), melds).unwrap();
        let shape = Shape::new(&hand);
        assert_eq!(
            shape.shanten(),
            reference::shanten(&shape.counts, open),
            "{hand:?}"
        );
        if len % 3 == 1 && round % 3 == 0 {
            assert_eq!(
                evaluate_hand(&hand, &view()).ukeire,
                reference::improving(&shape.counts, open),
                "{hand:?}"
            );
        }
    }
}

/// One tile of each kind, in [`kind_index`] order.
fn all_kinds() -> Vec<Tile> {
    let suits = crate::tile::Suit::ALL
        .into_iter()
        .flat_map(|suit| (1..=9).map(move |rank| Tile::numbered(suit, rank)));
    suits
        .chain(Wind::ALL.map(Tile::wind))
        .chain(Dragon::ALL.map(Tile::dragon))
        .collect()
}

#[test]
fn kinds_are_indexed_in_order() {
    let indices: Vec<usize> = all_kinds().into_iter().map(kind_index).collect();
    assert_eq!(indices, (0..KINDS).collect::<Vec<_>>());
}
