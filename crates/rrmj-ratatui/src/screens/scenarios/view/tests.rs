use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::widgets::menu_frame::{MenuLine, Props};

#[test]
fn the_footer_sits_under_the_scenarios() {
    let vm = ScenariosVm {
        frame: Props {
            title: "Scenarios".into(),
            lines: vec![
                MenuLine::Item {
                    label: "[calls] Chi".into(),
                    detail: Some("from the left".into()),
                    selected: true,
                },
                MenuLine::Blank,
                MenuLine::Hint("f cycle tag filter".into()),
            ],
            hints: Vec::new(),
        },
    };
    let mut terminal = Terminal::new(TestBackend::new(60, 24)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert!(
        row(9).contains("> [calls] Chi — from the left"),
        "{}",
        row(9)
    );
    assert!(row(11).contains("f cycle tag filter"), "{}", row(11));
}
