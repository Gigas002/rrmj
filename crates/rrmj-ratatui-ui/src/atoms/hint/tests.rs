use ratatui::style::Modifier;

use super::*;

#[test]
fn width_counts_characters_not_bytes() {
    assert_eq!(Hint::new("↑", "up").width(), 4);
}

#[test]
fn a_usable_hint_shows_its_key_in_bold() {
    let theme = Theme::dark();
    let [key, label] = Hint::new("q", "quit").spans(&theme);
    assert_eq!(key.content, "q");
    assert!(key.style.add_modifier.contains(Modifier::BOLD));
    assert_eq!(label.content, " quit");
}

#[test]
fn a_disabled_hint_is_muted() {
    let theme = Theme::dark();
    let [key, label] = Hint::new("q", "quit").enabled(false).spans(&theme);
    assert_eq!(key.style, theme.muted_style());
    assert_eq!(label.style, theme.muted_style());
}
