use super::*;

#[test]
fn the_value_is_highlighted_while_selected() {
    let theme = Theme::dark();
    let line = Field::new("Turn timer", "30 s", true).line(&theme);
    assert_eq!(line.spans[0].content, "> Turn timer: ");
    assert_eq!(line.spans[1].content, "30 s");
    assert_eq!(line.spans[1].style, theme.menu_selected_style());
    let line = Field::new("Turn timer", "30 s", false).line(&theme);
    assert_eq!(line.spans[0].content, "  Turn timer: ");
    assert_eq!(line.spans[1].style, theme.text_style());
}
