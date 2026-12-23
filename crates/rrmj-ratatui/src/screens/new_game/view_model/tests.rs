use rrmj_app::Timers;
use rrmj_core::ai::Difficulty;

use super::*;

#[test]
fn four_seats_four_settings_and_start() {
    let form = NewGame::new(Difficulty::Hard, 2, Timers::new(300, 30_000, 5_000));
    let vm = build(&form, &Keybinds::default_map());
    assert_eq!(vm.dialog.title, "New game setup");
    let seat = |name, player| FormLine::Field(FieldAtom::new(name, player, false));
    assert_eq!(
        vm.dialog.lines[..4],
        [
            seat("East", "CPU (Hard)"),
            seat("South", "CPU (Hard)"),
            seat("West", "Human"),
            seat("North", "CPU (Hard)"),
        ]
    );
    assert!(
        vm.dialog
            .lines
            .contains(&FormLine::Field(FieldAtom::new("Your seat", "West", false)))
    );
    assert_eq!(
        vm.dialog.lines.last(),
        Some(&FormLine::Confirm {
            label: "Start match".into(),
            selected: true
        })
    );
}
