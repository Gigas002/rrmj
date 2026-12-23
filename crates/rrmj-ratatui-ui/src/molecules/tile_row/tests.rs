use super::*;
use crate::atoms::tile::Emphasis;

fn text(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.to_string()).collect()
}

#[test]
fn tiles_follow_the_prefix_spaced_apart() {
    let theme = Theme::dark();
    let tiles = [
        TileFace::new("1m", false),
        TileFace::new("5pr", true).emphasis(Emphasis::Selected),
        TileFace::new("E", false),
    ];
    let row = line(Some(Span::raw("Hand ")), &tiles, &theme);
    assert_eq!(text(&row), "Hand 1m 5pr E");
    assert_eq!(row.spans[3].style, tiles[1].style(&theme));
    assert!(line(None, &[], &theme).spans.is_empty());
}

#[test]
fn a_long_row_wraps_between_tiles() {
    let theme = Theme::dark();
    let tiles = ["1m", "5pr", "E", "9s"].map(|label| TileFace::new(label, false));
    let rows = |width| -> Vec<String> { wrapped(&tiles, width, &theme).iter().map(text).collect() };
    assert_eq!(rows(11), ["1m 5pr E 9s"]);
    assert_eq!(rows(10), ["1m 5pr E", "9s"]);
}
