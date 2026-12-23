use super::*;

#[test]
fn the_entries_with_the_cursor_on_one() {
    let vm = build(&Pause::at(Item::MainMenu), &Keybinds::default_map());
    assert_eq!(vm.dialog.title, "Pause");
    assert_eq!(
        vm.dialog.lines[4],
        FormLine::Item {
            label: "Return to main menu".into(),
            selected: true
        }
    );
    assert_eq!(vm.dialog.lines.len(), 6);
    assert_eq!(vm.dialog.hints[2].label, "resume");
}
