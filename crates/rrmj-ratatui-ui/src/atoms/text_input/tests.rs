use super::*;

#[test]
fn a_focused_input_ends_in_a_cursor() {
    let theme = Theme::dark();
    let line = TextInput::new("~/a.json").line(&theme);
    assert_eq!(line.spans[0].content, "~/a.json");
    assert!(
        line.spans[1]
            .style
            .add_modifier
            .contains(Modifier::REVERSED)
    );
    let line = TextInput {
        focused: false,
        ..TextInput::new("x")
    }
    .line(&theme);
    assert_eq!(line.spans.len(), 1);
}
