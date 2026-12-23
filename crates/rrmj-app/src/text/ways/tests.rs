use rrmj_core::scoring::{WinType, Yaku};
use rrmj_core::tile::Tile;

use super::*;

fn way(shanten: i8, wait_count: usize, win_type: WinType) -> Recommendation {
    Recommendation {
        shanten,
        wait_count,
        win_tile: None,
        yaku: vec![Yaku::Pinfu, Yaku::MenzenTsumo],
        han: 3,
        fu: 20,
        dora: 1,
        aka_dora: 0,
        expected_points: 2_700,
        win_type,
        decomposition: PathDecomposition::empty(),
    }
}

/// It said `Ron (seat 3)`, and seats have no numbers anywhere else.
#[test]
fn how_far_it_is_and_who_it_would_win_from() {
    let names = SeatNames::new(1, 0);
    let heading = |shanten, waits, win_type| way_heading(&way(shanten, waits, win_type), names);
    assert_eq!(heading(-1, 0, WinType::Tsumo), "Complete — Tsumo");
    assert_eq!(heading(0, 1, WinType::Tsumo), "Tenpai (1 wait) — Tsumo");
    let ron = WinType::Ron { from: 2 };
    assert_eq!(heading(0, 3, ron), "Tenpai (3 waits) — Ron from South");
    assert_eq!(heading(1, 3, WinType::Tsumo), "1-shanten — Tsumo");
}

#[test]
fn what_it_is_worth() {
    let mut way = way(0, 1, WinType::Tsumo);
    let worth = "Pinfu, Menzen tsumo — 3 han / 20 fu — +2700";
    assert_eq!(way_worth(&way), [worth, "dora 1"]);
    way.aka_dora = 2;
    assert_eq!(way_worth(&way)[1], "dora 1, aka 2");
    (way.dora, way.aka_dora) = (0, 0);
    assert_eq!(way_worth(&way), [worth]);
}

#[test]
fn the_shape_has_the_discard_the_groups_and_what_is_missing() {
    let shape = PathDecomposition {
        groups: vec![
            PathGroup {
                tiles: vec![Tile::man(3), Tile::man(2), Tile::man(4)],
                open: false,
            },
            PathGroup {
                tiles: vec![Tile::pin(2); 3],
                open: true,
            },
        ],
        missing: vec![Tile::sou(2), Tile::sou(5)],
        suggested_discard: Some(Tile::sou(9)),
    };
    let lines = ["Discard 9s →", "2m3m4m [2p2p2p]", "Need +2s +5s"];
    assert_eq!(way_shape(&shape), lines);
    assert!(way_shape(&PathDecomposition::empty()).is_empty());
}
