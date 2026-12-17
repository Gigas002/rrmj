use super::*;

#[test]
fn tones_take_their_style_from_the_theme() {
    let theme = Theme::dark();
    assert_eq!(Tone::Text.style(&theme, false), theme.text_style());
    assert_eq!(Tone::Riichi.style(&theme, true), theme.riichi_style(true));
    assert_eq!(Tone::Danger.style(&theme, false).fg, Some(theme.danger));
    assert_eq!(Tone::default(), Tone::Text);
}

#[test]
fn only_the_actor_and_riichi_pulse() {
    let theme = Theme::dark();
    for tone in [Tone::Text, Tone::Status, Tone::Dora, Tone::Safe] {
        assert_eq!(tone.style(&theme, true), tone.style(&theme, false));
    }
    assert_ne!(
        Tone::Actor.style(&theme, true),
        Tone::Actor.style(&theme, false)
    );
}
