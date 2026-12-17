use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rrmj_ratatui_ui::atoms::hint::Hint;

use super::*;
use crate::widgets::menu_frame::{MenuLine, Props};

#[test]
fn the_menu_fills_the_terminal() {
    let vm = MainMenuVm {
        frame: Props {
            title: "Main menu".into(),
            lines: vec![MenuLine::Item {
                label: "Start game".into(),
                detail: None,
                selected: true,
            }],
            hints: vec![Hint::new("q", "quit")],
        },
    };
    let mut terminal = Terminal::new(TestBackend::new(60, 24)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert!(row(8).starts_with("┌Main menu"), "{}", row(8));
    assert!(row(9).contains("> Start game"), "{}", row(9));
    assert!(
        row(20).ends_with('┘'),
        "the box ends above the hints: {}",
        row(20)
    );
    assert_eq!(row(21).trim(), "q quit");
}
