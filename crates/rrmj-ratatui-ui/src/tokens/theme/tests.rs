use super::*;

#[test]
fn every_id_names_its_palette_and_unknown_names_fall_back() {
    for id in Theme::IDS {
        assert_eq!(Theme::named(id).id, id);
    }
    assert_eq!(Theme::named("nope"), Theme::dark());
    assert_eq!(Theme::default(), Theme::dark());
}

#[test]
fn high_contrast_uses_no_hue_for_meaning() {
    let theme = Theme::high_contrast();
    for colour in [
        theme.dora,
        theme.riichi,
        theme.danger,
        theme.safe,
        theme.red_tile,
    ] {
        assert_eq!(colour, Color::White);
    }
}

#[test]
fn pulsing_adds_a_blink() {
    let theme = Theme::dark();
    assert!(
        theme
            .actor_style(true)
            .add_modifier
            .contains(Modifier::RAPID_BLINK)
    );
    assert!(
        !theme
            .actor_style(false)
            .add_modifier
            .contains(Modifier::RAPID_BLINK)
    );
    assert!(
        theme
            .riichi_style(true)
            .add_modifier
            .contains(Modifier::SLOW_BLINK)
    );
}
