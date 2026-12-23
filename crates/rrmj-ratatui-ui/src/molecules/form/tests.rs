use super::*;

#[test]
fn the_cursor_is_only_on_a_selected_entry() {
    let theme = Theme::dark();
    let selected = confirm_line("Start match", true, &theme);
    assert_eq!(selected.to_string(), "> Start match");
    assert!(
        selected.spans[0]
            .style
            .add_modifier
            .contains(Modifier::BOLD)
    );
    let other = confirm_line("Start match", false, &theme);
    assert_eq!(other.to_string(), "  Start match");
    assert_eq!(other.spans[0].style, theme.text_style());
}
