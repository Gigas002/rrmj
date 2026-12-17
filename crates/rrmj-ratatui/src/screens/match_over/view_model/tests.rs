use super::*;

#[test]
fn a_line_per_seat() {
    let vm = build(
        &MatchOver::new([31_000, 24_000, 25_000, 20_000]),
        &Keybinds::default_map(),
    );
    assert_eq!(vm.dialog.lines[0], FormLine::Text("East: 31000".into()));
    assert_eq!(vm.dialog.lines[3], FormLine::Text("North: 20000".into()));
    assert_eq!(
        vm.dialog.lines[5],
        FormLine::Text("Press Enter to return to menu".into())
    );
}
