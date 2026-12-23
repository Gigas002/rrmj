use super::*;

#[test]
fn a_label_is_its_text_in_its_tone() {
    let theme = Theme::dark();
    let span = Label::new("Dora", Tone::Dora).span(&theme);
    assert_eq!(span.content, "Dora");
    assert_eq!(span.style, theme.dora_style());
}
