use super::*;

#[test]
fn the_seat_its_player_and_difficulty() {
    let theme = Theme::dark();
    let row = props(1, PlayerSlot::Cpu, Difficulty::Hard, false, true);
    assert_eq!(row.seat, "South");
    let line = line(&row, &theme);
    let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(text, "South: [CPU]  (Hard)");
    assert_eq!(line.spans[1].style, theme.text_style());
    assert_eq!(line.spans[3].style, theme.menu_selected_style());
}
