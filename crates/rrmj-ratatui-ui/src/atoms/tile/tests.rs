use ratatui::style::Color;

use super::*;

#[test]
fn the_strongest_role_wins() {
    assert_eq!(
        Emphasis::strongest(true, true, true, true, true),
        Emphasis::Selected
    );
    assert_eq!(
        Emphasis::strongest(false, true, true, true, true),
        Emphasis::RecentDiscard
    );
    assert_eq!(
        Emphasis::strongest(false, false, true, true, true),
        Emphasis::Drawn
    );
    assert_eq!(
        Emphasis::strongest(false, false, false, true, true),
        Emphasis::Matched
    );
    assert_eq!(
        Emphasis::strongest(false, false, false, false, true),
        Emphasis::Dora
    );
    assert_eq!(
        Emphasis::strongest(false, false, false, false, false),
        Emphasis::Plain
    );
}

#[test]
fn a_red_five_is_red_until_emphasised() {
    let theme = Theme::dark();
    let tile = TileFace::new("5pr", true);
    assert_eq!(tile.style(&theme).fg, Some(Color::Red));
    assert_eq!(tile.span(&theme).content, "5pr");
    let selected = tile.emphasis(Emphasis::Selected).style(&theme);
    assert_eq!(selected.fg, Some(theme.selected));
    assert!(selected.add_modifier.contains(Modifier::REVERSED));
}

#[test]
fn every_emphasis_differs_from_plain() {
    let theme = Theme::dark();
    let plain = TileFace::new("1m", false).style(&theme);
    for emphasis in [
        Emphasis::Dora,
        Emphasis::Matched,
        Emphasis::Drawn,
        Emphasis::RecentDiscard,
        Emphasis::Selected,
    ] {
        assert_ne!(
            TileFace::new("1m", false).emphasis(emphasis).style(&theme),
            plain
        );
    }
}
