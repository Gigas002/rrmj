use super::*;
use crate::atoms::tile::Emphasis;

fn text(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.to_string()).collect()
}

#[test]
fn tiles_follow_the_prefix_with_the_separator_between() {
    let theme = Theme::dark();
    let tiles = [
        TileFace::new("1m", false),
        TileFace::new("5pr", true).emphasis(Emphasis::Selected),
        TileFace::new("E", false),
    ];
    let spaced = line(Some(Span::raw("Hand ")), &tiles, " ", &theme);
    assert_eq!(text(&spaced), "Hand 1m 5pr E");
    assert_eq!(spaced.spans[3].style, tiles[1].style(&theme));
    assert_eq!(text(&line(None, &tiles, "", &theme)), "1m5prE");
    assert!(line(None, &[], " ", &theme).spans.is_empty());
}
