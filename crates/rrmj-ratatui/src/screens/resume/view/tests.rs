use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rrmj_ratatui_ui::atoms::field::Field;

use super::*;
use crate::widgets::form_dialog::{FormLine, Props};

#[test]
fn the_saved_seat_and_the_choice() {
    let vm = ResumeVm {
        dialog: Props {
            title: "Load game — choose seat".into(),
            lines: vec![
                FormLine::Fact {
                    label: "Originally played as".into(),
                    value: "South".into(),
                },
                FormLine::Field(Field::new("Your seat", "South (recommended)", true)),
            ],
            hints: Vec::new(),
            width_pct: 80,
            height_pct: 76,
        },
    };
    let mut terminal = Terminal::new(TestBackend::new(50, 20)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..50).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..20).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(top > 0, "centred, not at the top");
    assert!(
        row(top).contains("┌Load game — choose seat"),
        "{}",
        row(top)
    );
    assert!(
        row(top + 1).contains("│Originally played as: South"),
        "{}",
        row(top + 1)
    );
    assert!(
        row(top + 2).contains("│> Your seat: South (recommended)"),
        "{}",
        row(top + 2)
    );
}
