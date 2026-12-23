use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rrmj_core::game::Game;
use rrmj_core::rules::RulesConfig;
use rrmj_ratatui_ui::atoms::tile::Emphasis;

use super::*;

fn view(seat: usize) -> PlayerView {
    let game = Game::new(RulesConfig::standard(), 7).unwrap();
    PlayerView::from_game(&game, seat)
}

#[test]
fn the_seat_shown_is_first_and_sees_its_tiles() {
    let view = view(2);
    let props = props(&Board {
        view: &view,
        live_remaining: 70,
        turn_seat: Some(view.current_actor),
        selected: Some(0),
        recent_discard: None,
        furiten: true,
        aka_dora: true,
    });
    let names: Vec<&str> = props.seats.iter().map(|s| s.name.as_str()).collect();
    let furiten = props.seats.each_ref().map(|s| s.furiten);
    assert_eq!(
        furiten,
        [true, false, false, false],
        "it is told of you alone"
    );
    assert_eq!(
        names,
        [
            "West (You)",
            "North (Right)",
            "East (Across)",
            "South (Left)"
        ]
    );
    let Hand::Own(tiles) = &props.seats[0].hand else {
        panic!("the seat shown sees its hand");
    };
    assert_eq!(tiles.len(), view.own_concealed.len());
    assert_eq!(tiles[0].emphasis, Emphasis::Selected);
    assert!(matches!(props.seats[1].hand, Hand::Hidden(13)));
    let active: Vec<bool> = props.seats.iter().map(|s| s.active).collect();
    assert_eq!(active.iter().filter(|a| **a).count(), 1, "one seat's turn");
    assert_eq!(props.center.live_remaining, 70);
}

#[test]
fn a_drawn_tile_is_its_last_copy() {
    let hand = [Tile::man(8), Tile::man(8), Tile::sou(1)];
    assert_eq!(drawn_index(&hand, Some(Tile::man(8))), Some(1));
    assert_eq!(drawn_index(&hand, None), None);
}

#[test]
fn every_seat_and_the_middle_are_drawn() {
    let view = view(0);
    let props = props(&Board {
        view: &view,
        live_remaining: 70,
        turn_seat: None,
        selected: None,
        recent_discard: None,
        furiten: true,
        aka_dora: true,
    });
    let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
    let Ok(_) = terminal.draw(|f| render(&props, &Theme::dark(), f, f.area()));
    let buf = terminal.backend().buffer();
    let screen: String = (0..40)
        .map(|y| (0..100).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n")
        .collect();
    for title in [
        "East (You)",
        "South (Right)",
        "West (Across)",
        "North (Left)",
        "Table",
    ] {
        assert!(
            screen.contains(&format!("┌{title}")),
            "{title} missing:\n{screen}"
        );
    }
}

#[test]
fn the_heights_fill_the_area_with_the_own_panel_first() {
    for height in 0..80 {
        let [across, middle, own] = heights(height);
        assert_eq!(across + middle + own, height, "{height} rows");
        assert!(own >= height.min(5), "{height} rows: own {own}");
        for panel in [across, middle] {
            assert!(panel == 0 || panel >= LEAST, "{height} rows: {panel}");
        }
    }
    assert_eq!(heights(18), [5, 7, 6]);
}
