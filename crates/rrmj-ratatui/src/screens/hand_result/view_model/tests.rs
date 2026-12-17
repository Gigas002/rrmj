use rrmj_app::text::HandResultSummary;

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
            FormLine::Blank,
            FormLine::Text("Press Enter to continue".into()),
        ]
    );
}
