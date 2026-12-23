use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;

fn props() -> Props {
    Props {
        name: "South (Right)".into(),
        dealer: true,
        score: 25_000,
        riichi: true,
        furiten: false,
        active: false,
        melds: vec![("pon".into(), vec![TileFace::new("5p", false); 3])],
        river: vec![TileFace::new("1m", false), TileFace::new("9s", false)],
        hand: Hand::Hidden(10),
        align: Alignment::Left,
    }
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
    assert!(row(3).contains("pon: 5p 5p 5p"), "{}", row(3));
    assert!(row(5).contains("River"), "{}", row(5));
    assert!(row(6).contains("1m 9s"), "{}", row(6));
    assert!(row(8).contains("Hand (10 concealed)"), "{}", row(8));
}

fn text(lines: &[Line]) -> Vec<String> {
    lines.iter().map(ToString::to_string).collect()
}

#[test]
fn the_seat_shown_has_its_tiles_and_an_empty_hand_says_nothing() {
    let theme = Theme::dark();
    let own = Props {
        hand: Hand::Own(vec![TileFace::new("S", false)]),
        melds: Vec::new(),
        river: Vec::new(),
        ..props()
    };
    let shown = content(&own, &theme, 38, 10);
    assert_eq!(text(&shown.lines)[2..], ["Hand"]);
    assert_eq!(text(&shown.hand), ["S"]);
    let none = Props {
        hand: Hand::Hidden(0),
        ..own
    };
    assert_eq!(
        content(&none, &theme, 38, 10).lines.len(),
        2,
        "the header and a blank line"
    );
}

#[test]
fn without_room_the_score_moves_to_the_frame_and_the_newest_discards_stay() {
    let theme = Theme::dark();
    let river = (1..=9).map(|n| TileFace::new(format!("{n}s"), false));
    let busy = Props {
        river: river.collect(),
        melds: vec![
            ("pon".into(), vec![TileFace::new("5p", false); 3]),
            ("chi".into(), vec![TileFace::new("1m", false); 3]),
        ],
        ..props()
    };
    let shown = content(&busy, &theme, 22, 2);
    assert_eq!(text(&shown.lines), ["8s 9s", "[5p 5p 5p] [1m 1m 1m]"]);
    assert_eq!(
        shown.standing.map(|line| line.to_string()).as_deref(),
        Some(" 25000 RIICHI ")
    );
    let shown = content(&busy, &theme, 22, 3);
    assert_eq!(text(&shown.lines)[0], "1s 2s 3s 4s 5s 6s 7s");
}

#[test]
fn the_own_hand_is_the_last_to_lose_its_room() {
    let own = Props {
        hand: Hand::Own(vec![TileFace::new("5pr", true); 14]),
        ..props()
    };
    for height in 1..12 {
        let shown = content(&own, &Theme::dark(), 60, height);
        assert_eq!(text(&shown.hand), [["5pr"; 14].join(" ")], "{height} rows");
        assert!(shown.lines.len() < height, "{height} rows");
    }
}

#[test]
fn furiten_is_told_beside_the_score_with_room_and_without() {
    let theme = Theme::dark();
    let furiten = Props {
        furiten: true,
        ..props()
    };
    let roomy = content(&furiten, &theme, 38, 10);
    assert_eq!(
        text(&roomy.lines)[0],
        "South (Right)   25000 RIICHI FURITEN"
    );
    let tight = content(&furiten, &theme, 38, 2).standing.unwrap();
    assert_eq!(tight.to_string(), " 25000 RIICHI FURITEN ");
}
