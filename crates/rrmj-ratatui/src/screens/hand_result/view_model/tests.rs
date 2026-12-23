use rrmj_app::text::HandResultSummary;
use rrmj_ratatui_ui::atoms::hint::Hint;

use super::*;

#[test]
fn the_title_the_lines_and_how_to_go_on() {
    let result = HandResult::new(HandResultSummary {
        title: "Exhaustive draw".into(),
        lines: vec!["Tenpai: East".into()],
    });
    let vm = build(&result, &Keybinds::default_map());
    assert_eq!(
        vm.dialog.lines,
        [
            FormLine::Text("Exhaustive draw".into()),
            FormLine::Text("Tenpai: East".into()),
        ]
    );
    assert_eq!(vm.dialog.hints, [Hint::new("Enter", "continue")]);
}
