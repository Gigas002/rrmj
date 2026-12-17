use super::*;

#[test]
fn one_line_per_entry_with_the_cursor_on_one() {
    let theme = Theme::dark();
    let lines = lines(&["Resume", "Save game…", "Quit"], 1, &theme);
    let text: Vec<String> = lines
        .iter()
        .map(|l| l.spans[0].content.to_string())
        .collect();
    assert_eq!(text, ["  Resume", "> Save game…", "  Quit"]);
}
