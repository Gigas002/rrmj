use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::widgets::form_dialog::{FormLine, Props};
use crate::widgets::seat_row;

#[test]
fn the_form_sits_over_the_menu() {
    let vm = NewGameVm {
        dialog: Props {
            title: "New game setup".into(),
            lines: vec![
                FormLine::Seat(seat_row::Props {
                    seat: "East".into(),
                    slot: "Human".into(),
                    difficulty: "Medium".into(),
                    slot_selected: true,
                    difficulty_selected: false,
                }),
                FormLine::Confirm {
                    label: "Start match".into(),
                    selected: false,
                },
            ],
            hints: Vec::new(),
            width_pct: 80,
            height_pct: 78,
        },
    };
    let mut terminal = Terminal::new(TestBackend::new(50, 20)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..50).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..20).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(top > 0, "centred, not at the top");
    assert!(row(top).contains("┌New game setup"), "{}", row(top));
    assert!(
        row(top + 1).contains("│East: [Human]  (Medium)"),
        "{}",
        row(top + 1)
    );
    assert!(row(top + 2).contains("│> Start match"), "{}", row(top + 2));
}
