use super::*;

#[test]
fn the_selected_entry_has_the_cursor_mark() {
    let theme = Theme::dark();
    let line = MenuItem::new("Start game", true).line(&theme);
    assert_eq!(line.spans[0].content, "> Start game");
    assert_eq!(line.spans[0].style, theme.menu_selected_style());
    let line = MenuItem::new("Load game", false).line(&theme);
    assert_eq!(line.spans[0].content, "  Load game");
    assert_eq!(line.spans[0].style, theme.text_style());
}
