use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;

fn props() -> Props {
    Props {
        name: "South (Right)".into(),
        dealer: true,
        score: 25_000,
        riichi: true,
        active: false,
        melds: vec![("pon".into(), vec![TileFace::new("5p", false); 3])],
        river: vec![TileFace::new("1m", false), TileFace::new("9s", false)],
        hand: Hand::Hidden(10),
        align: Alignment::Left,
    }
}

#[test]
fn seats_are_named_from_the_seat_shown() {
    assert_eq!(seat_label(0, 0), "East (You)");
    assert_eq!(seat_label(1, 0), "South (Right)");
    assert_eq!(seat_label(0, 1), "East (Left)");
    assert_eq!(seat_label(3, 1), "North (Across)");
}

#[test]
fn the_header_melds_river_and_hidden_hand() {
    let mut terminal = Terminal::new(TestBackend::new(40, 12)).unwrap();
    let Ok(_) = terminal.draw(|f| render(&props(), &Theme::dark(), f, f.area()));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..40).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert!(row(0).starts_with("┌South (Right) · dealer"), "{}", row(0));
    assert!(
        row(1).contains("South (Right)   25000 RIICHI"),
        "{}",
        row(1)
    );
    assert!(row(3).contains("pon: 5p5p5p"), "{}", row(3));
    assert!(row(5).contains("River"), "{}", row(5));
    assert!(row(6).contains("1m9s"), "{}", row(6));
    assert!(row(8).contains("Hand (10 concealed)"), "{}", row(8));
}

#[test]
fn the_seat_shown_has_its_tiles_and_an_empty_hand_says_nothing() {
    let theme = Theme::dark();
    let own = Props {
        hand: Hand::Own(vec![TileFace::new("3z", false)]),
        melds: Vec::new(),
        river: Vec::new(),
        ..props()
    };
    let text: Vec<String> = lines(&own, &theme)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(text[2..], ["Hand", "3z"]);
    let none = Props {
        hand: Hand::Hidden(0),
        ..own
    };
    assert_eq!(lines(&none, &theme).len(), 2, "the header and a blank line");
}
