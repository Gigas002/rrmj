use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::widgets::form_dialog::{FormLine, Props};

#[test]
fn the_result_in_the_middle() {
    let vm = HandResultVm {
        dialog: Props {
            title: "Hand result".into(),
            lines: vec![FormLine::Text("Ron".into())],
            hints: Vec::new(),
            width_pct: 65,
            height_pct: 55,
        },
    };
    let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..20).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(row(top).contains("┌Hand result"), "{}", row(top));
    assert!(row(top + 1).contains("│Ron"), "{}", row(top + 1));
}
