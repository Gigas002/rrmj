use crate::rules::recommendations::{PathDecomposition, Recommendation, sort_recommendations};
use crate::scoring::{WinType, Yaku};

#[test]
fn sort_prefers_higher_expected_points() {
    let mut paths = vec![
        Recommendation {
            shanten: 0,
            wait_count: 4,
            win_tile: None,
            yaku: vec![Yaku::Tanyao],
            han: 1,
            fu: 30,
            dora: 0,
            aka_dora: 0,
            expected_points: 1_000,
            win_type: WinType::Ron { from: 0 },
            decomposition: PathDecomposition::empty(),
        },
        Recommendation {
            shanten: 0,
            wait_count: 2,
            win_tile: None,
            yaku: vec![Yaku::Pinfu, Yaku::MenzenTsumo],
            han: 2,
            fu: 20,
            dora: 0,
            aka_dora: 0,
            expected_points: 2_000,
            win_type: WinType::Tsumo,
            decomposition: PathDecomposition::empty(),
        },
    ];
    sort_recommendations(&mut paths);
    assert_eq!(paths[0].expected_points, 2_000);
}

/// In riichi the ura dora counted before the win: the list told what the wall still hides.
#[test]
fn the_hidden_ura_dora_are_not_counted() {
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use crate::rules::RulesConfig;
    use crate::state::HandState;
    use crate::tile::Tile;
    use crate::wall::Wall;

    let config = RulesConfig::standard();
    let tiles = [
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
        Tile::pin(7),
        Tile::pin(8),
    ];
    for seed in 0..20 {
        let mut wall = Wall::new(&config, StdRng::seed_from_u64(seed));
        let deal = wall.deal(0).unwrap();
        let mut state = HandState::from_deal(wall, deal, config.clone());
        state.is_dealer_first_turn = false;
        state.set_concealed(1, tiles.to_vec());
        state.riichi[1] = true;
        let paths = crate::rules::recommendations(&state, 1, &config, 8);
        assert!(!paths.is_empty());
        for path in paths {
            let yaku: u8 = path.yaku.iter().map(|yaku| yaku.closed_han()).sum();
            assert_eq!(path.han, yaku + path.dora + path.aka_dora, "seed {seed}");
        }
    }
}
