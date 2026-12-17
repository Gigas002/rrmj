use super::*;

#[test]
fn fields_then_the_confirm_entry() {
    let theme = Theme::dark();
    let fields = [
        Field::new("Your seat", "East", false),
        Field::new("Turn timer", "30 s", true),
    ];
    let lines = lines(&fields, "Start match", false, &theme);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2].spans[0].content, "> Start match");
    assert_eq!(lines[2].spans[0].style, theme.text_style());
    let lines = super::lines(&fields, "Start match", true, &theme);
    assert!(
        lines[2].spans[0]
            .style
            .add_modifier
            .contains(Modifier::BOLD)
    );
}
