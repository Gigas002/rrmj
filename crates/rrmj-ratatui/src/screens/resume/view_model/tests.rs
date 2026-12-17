use super::*;

fn field(lines: &[FormLine], label: &str) -> Option<FieldAtom> {
    lines.iter().find_map(|line| match line {
        FormLine::Field(field) if field.label == label => Some(field.clone()),
        _ => None,
    })
}

#[test]
fn a_save_shows_its_seat_and_pacing() {
    let mut picker = Resume::new(Kind::Save, crate::screens::resume::tests::setup());
    let vm = build(&picker, &Keybinds::default_map());
    assert_eq!(vm.dialog.title, "Load game — choose seat");
    assert_eq!(vm.dialog.lines[0], FormLine::Text("Save: East 2".into()));
    assert!(vm.dialog.lines.contains(&FormLine::Fact {
        label: "Originally played as".into(),
        value: "West".into()
    }));
    let seat = field(&vm.dialog.lines, "Your seat").unwrap();
    assert_eq!(seat.value, "West (recommended)");
    assert!(seat.selected);
    assert!(field(&vm.dialog.lines, "Turn timer").is_some());
    assert_eq!(
        vm.dialog.lines.last(),
        Some(&FormLine::Confirm {
            label: "Load game".into(),
            selected: false
        })
    );

    picker.key(
        crate::ui::input::Key::new(
            ratatui::crossterm::event::KeyCode::Char(' '),
            ratatui::crossterm::event::KeyModifiers::NONE,
        ),
        &Keybinds::default_map(),
    );
    let vm = build(&picker, &Keybinds::default_map());
    let seat = field(&vm.dialog.lines, "Your seat").unwrap();
    assert_eq!(seat.value, "North (study / alternate seat)");
}

#[cfg(feature = "debug-menu")]
#[test]
fn a_debug_scenario_shows_its_description_and_no_pacing() {
    let picker = Resume::new(Kind::Debug, crate::screens::resume::tests::setup());
    let vm = build(&picker, &Keybinds::default_map());
    assert_eq!(vm.dialog.title, "Debug scenario — choose seat");
    assert_eq!(vm.dialog.lines[1], FormLine::Hint("about".into()));
    assert!(field(&vm.dialog.lines, "Turn timer").is_none());
}
