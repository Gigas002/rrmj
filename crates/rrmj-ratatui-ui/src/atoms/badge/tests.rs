use super::*;

#[test]
fn a_badge_follows_a_space_in_its_tone() {
    let theme = Theme::dark();
    let span = Badge::new("RIICHI", Tone::Riichi)
        .pulsing(true)
        .span(&theme);
    assert_eq!(span.content, " RIICHI");
    assert_eq!(span.style, theme.riichi_style(true));
    let span = Badge::new("DEALER", Tone::Status).span(&theme);
    assert_eq!(span.style, theme.status_style());
}
