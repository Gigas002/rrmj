use crate::hand::{Concealed, Hand};
use crate::rules::standard::win;
use crate::tile::Tile;

#[test]
fn tenpai_after_discard_keeps_wait() {
    let waiting = vec![
        Tile::man(2),
        Tile::man(3),
        Tile::man(4),
        Tile::pin(3),
        Tile::pin(4),
        Tile::pin(5),
        Tile::sou(6),
        Tile::sou(7),
        Tile::sou(8),
        Tile::sou(9),
        Tile::sou(9),
        Tile::sou(9),
        Tile::pin(2),
    ];
    let mut after_draw = waiting.clone();
    after_draw.push(Tile::pin(2));
    let hand = Hand::new(Concealed::from_tiles(after_draw), vec![]).unwrap();

    assert!(win::is_tenpai_after_discard(&hand, Tile::pin(2)));
    assert!(!win::is_tenpai_after_discard(&hand, Tile::man(9)));
}

#[test]
fn tanyao_fixture_is_winning() {
    let hand = Hand::new(
        Concealed::from_tiles(vec![
            Tile::man(2),
            Tile::man(3),
            Tile::man(4),
            Tile::pin(3),
            Tile::pin(4),
            Tile::pin(5),
            Tile::sou(6),
            Tile::sou(7),
            Tile::sou(8),
            Tile::sou(5),
            Tile::sou(5),
            Tile::sou(5),
            Tile::pin(2),
            Tile::pin(2),
        ]),
        vec![],
    )
    .unwrap();
    assert!(win::is_winning_hand(&hand, Some(Tile::pin(2))));
}

#[test]
fn open_hand_tsumo_does_not_double_count_win_tile() {
    use crate::hand::Meld;
    use crate::tile::{Dragon, Suit};

    let hand = Hand::new(
        Concealed::from_tiles(vec![
            Tile::sou(2),
            Tile::sou(2),
            Tile::red_five(Suit::Sou),
            Tile::sou(6),
            Tile::sou(7),
        ]),
        vec![
            Meld::pon(
                [Tile::dragon(Dragon::White); 3],
                Tile::dragon(Dragon::White),
            )
            .unwrap(),
            Meld::chi([Tile::pin(5), Tile::pin(6), Tile::pin(7)], Tile::pin(6)).unwrap(),
            Meld::chi(
                [Tile::red_five(Suit::Man), Tile::man(6), Tile::man(7)],
                Tile::red_five(Suit::Man),
            )
            .unwrap(),
        ],
    )
    .unwrap();

    assert!(win::is_winning_hand(&hand, Some(Tile::sou(2))));
}

fn closed(spec: &str) -> Hand {
    let tiles = spec.split(' ').map(|t| t.parse().unwrap()).collect();
    Hand::new(Concealed::from_tiles(tiles), vec![]).unwrap()
}

/// Four of a kind counted as two pairs in the shape check, so a hand that can never win was
/// tenpai: riichi was offered and noten payments collected on it.
#[test]
fn four_of_a_kind_is_not_two_pairs() {
    assert!(!win::is_winning_hand(
        &closed("1m 1m 1m 1m 4m 4m 7p 7p 9p 9p E E S S"),
        None
    ));
    assert!(!win::is_tenpai(&closed(
        "1m 1m 1m 1m 4m 4m 7p 7p 9p 9p E E S"
    )));
    assert!(win::is_tenpai(&closed(
        "1m 1m 2s 2s 4m 4m 7p 7p 9p 9p E E S"
    )));
}

/// Whether sorted `tiles` split into triplets and sequences, trying both everywhere: the
/// plain way, to check the counting one against.
fn splits_plainly(tiles: &[Tile]) -> bool {
    let Some(&first) = tiles.first() else {
        return true;
    };
    let without = |set: [Tile; 3]| {
        let mut rest = tiles.to_vec();
        for tile in set {
            rest.remove(rest.iter().position(|&t| t == tile)?);
        }
        Some(rest)
    };
    let sequence = first
        .suit()
        .zip(first.rank().filter(|&rank| rank <= 7))
        .map(|(suit, rank)| [0, 1, 2].map(|step| Tile::numbered(suit, rank + step)));
    [Some([first; 3]), sequence]
        .into_iter()
        .flatten()
        .filter_map(without)
        .any(|rest| splits_plainly(&rest))
}

/// Random tiles of one or two suits, where triplets and sequences compete, win exactly when
/// some pair leaves sets by the plain search; plenty of both answers.
#[test]
fn random_hands_win_as_the_plain_search_says() {
    use rand::rngs::StdRng;
    use rand::seq::SliceRandom;
    use rand::{RngExt, SeedableRng};
    let mut rng = StdRng::seed_from_u64(3);
    let mut wins = 0;
    for round in 0..4000 {
        // Fewer kinds make more complete hands.
        let ranks = rng.random_range(4..=9_u8);
        let mut pool: Vec<Tile> = (1..=ranks).flat_map(|rank| [Tile::man(rank); 4]).collect();
        if round % 2 == 0 {
            pool.extend((1..=3).flat_map(|rank| [Tile::sou(rank); 4]));
        }
        pool.shuffle(&mut rng);
        pool.truncate(14);
        pool.sort();
        let pairs = pool.chunks(2).all(|p| p[0] == p[1]) && pool.windows(3).all(|w| w[0] != w[2]);
        let expected = pairs
            || pool.iter().enumerate().any(|(i, &tile)| {
                let mut rest = pool.clone();
                rest.get(i + 1) == Some(&tile) && {
                    rest.drain(i..=i + 1);
                    splits_plainly(&rest)
                }
            });
        wins += usize::from(expected);
        let hand = Hand::new(Concealed::from_tiles(pool), vec![]).unwrap();
        assert_eq!(win::is_winning_hand(&hand, None), expected, "{hand:?}");
    }
    assert!((200..3800).contains(&wins), "{wins} wins of 4000");
}

#[test]
fn kokushi_needs_every_terminal_and_honor() {
    let thirteen = "1m 9m 1p 9p 1s 9s E S W N wd gd rd";
    assert!(win::is_winning_hand(
        &closed(&format!("{thirteen} 9s")),
        None
    ));
    assert!(!win::is_winning_hand(
        &closed(&format!("{thirteen} 2s")),
        None
    ));
    assert_eq!(win::wait_kinds(&closed(thirteen)).len(), 13);
}
