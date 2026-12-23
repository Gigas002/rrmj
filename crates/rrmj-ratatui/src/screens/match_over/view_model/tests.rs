use rrmj_ratatui_ui::atoms::hint::Hint;

use rrmj_app::text::SeatNames;

use super::*;

#[test]
fn the_seats_by_score() {
    let vm = build(
        &MatchOver::new([24_000, 31_000, 25_000, 20_000], SeatNames::new(3, 0)),
        &Keybinds::default_map(),
    );
    assert_eq!(
        vm.dialog.lines[0],
        FormLine::Text("1. West (Right): 31000".into())
    );
    assert_eq!(
        vm.dialog.lines[3],
        FormLine::Text("4. East (Left): 20000".into())
    );
    assert_eq!(vm.dialog.hints, [Hint::new("Enter", "main menu")]);
}
