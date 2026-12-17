use rrmj_app::Timers;
use rrmj_core::ai::Difficulty;

use super::*;

#[test]
fn four_seats_four_settings_and_start() {
    let form = NewGame::new(Difficulty::Hard, 2, Timers::new(300, 30_000, 5_000));
    let vm = build(&form, &Keybinds::default_map());
    assert_eq!(vm.dialog.title, "New game setup");
    let seats: Vec<&seat_row::Props> = vm
        .dialog
        .lines
        .iter()
        .filter_map(|line| match line {
            FormLine::Seat(seat) => Some(seat),
            _ => None,
        })
        .collect();
    assert_eq!(seats.len(), 4);
    assert!(seats[0].slot_selected, "the cursor starts on East's player");
    assert_eq!(seats[1].difficulty, "Hard");
    assert!(
        vm.dialog
            .lines
            .contains(&FormLine::Field(FieldAtom::new("Your seat", "West", false)))
    );
    assert_eq!(
        vm.dialog.lines.last(),
        Some(&FormLine::Confirm {
            label: "Start match".into(),
            selected: false
        })
    );
}
